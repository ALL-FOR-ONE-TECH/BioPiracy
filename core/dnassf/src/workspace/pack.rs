use anyhow::{anyhow, Result};
use super::format::{Serializer, WorkspacePayload};

/// Pack workspace payload using specified serializer
pub fn pack_workspace_payload(
    payload: &WorkspacePayload,
    serializer: Serializer,
) -> Result<Vec<u8>> {
    match serializer {
        Serializer::Bincode => {
            bincode::serialize(payload)
                .map_err(|e| anyhow!("ERR_BINCODE_SERIALIZE: {}", e))
        }
        Serializer::MessagePack => {
            rmp_serde::to_vec(payload)
                .map_err(|e| anyhow!("ERR_MSGPACK_SERIALIZE: {}", e))
        }
        Serializer::Protobuf => {
            Err(anyhow!("ERR_PROTOBUF_NOT_IMPLEMENTED: Protobuf serialization not yet implemented"))
        }
    }
}

/// Unpack workspace payload using specified serializer
pub fn unpack_workspace_payload(
    data: &[u8],
    serializer: Serializer,
) -> Result<WorkspacePayload> {
    match serializer {
        Serializer::Bincode => {
            bincode::deserialize(data)
                .map_err(|e| anyhow!("ERR_BINCODE_DESERIALIZE: {}", e))
        }
        Serializer::MessagePack => {
            rmp_serde::from_slice(data)
                .map_err(|e| anyhow!("ERR_MSGPACK_DESERIALIZE: {}", e))
        }
        Serializer::Protobuf => {
            Err(anyhow!("ERR_PROTOBUF_NOT_IMPLEMENTED: Protobuf deserialization not yet implemented"))
        }
    }
}

/// Compress payload with LZ4 if size exceeds threshold
pub fn maybe_compress(data: &[u8], threshold_bytes: usize) -> Result<(Vec<u8>, bool)> {
    if data.len() > threshold_bytes {
        let compressed = lz4::block::compress(data, Some(lz4::block::CompressionMode::HIGHCOMPRESSION(9)), false)
            .map_err(|e| anyhow!("ERR_LZ4_COMPRESS: {}", e))?;
        
        // Only use compressed if it's actually smaller
        if compressed.len() < data.len() {
            Ok((compressed, true))
        } else {
            Ok((data.to_vec(), false))
        }
    } else {
        Ok((data.to_vec(), false))
    }
}

/// Decompress LZ4 payload
pub fn decompress(data: &[u8], max_size: i32) -> Result<Vec<u8>> {
    lz4::block::decompress(data, Some(max_size))
        .map_err(|e| anyhow!("ERR_LZ4_DECOMPRESS: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace::format::WorkspaceMetadata;

    #[test]
    fn test_bincode_roundtrip() {
        let metadata = WorkspaceMetadata::new(
            "Test Workspace".to_string(),
            "alice".to_string(),
            "fp123".to_string(),
            Serializer::Bincode,
        );
        let payload = WorkspacePayload {
            metadata,
            sqlite_db: vec![1, 2, 3, 4, 5],
        };

        let packed = pack_workspace_payload(&payload, Serializer::Bincode).unwrap();
        let unpacked = unpack_workspace_payload(&packed, Serializer::Bincode).unwrap();

        assert_eq!(unpacked.sqlite_db, vec![1, 2, 3, 4, 5]);
        assert_eq!(unpacked.metadata.workspace_name, "Test Workspace");
    }

    #[test]
    fn test_msgpack_roundtrip() {
        let metadata = WorkspaceMetadata::new(
            "Test Workspace".to_string(),
            "alice".to_string(),
            "fp123".to_string(),
            Serializer::MessagePack,
        );
        let payload = WorkspacePayload {
            metadata,
            sqlite_db: vec![1, 2, 3, 4, 5],
        };

        let packed = pack_workspace_payload(&payload, Serializer::MessagePack).unwrap();
        let unpacked = unpack_workspace_payload(&packed, Serializer::MessagePack).unwrap();

        assert_eq!(unpacked.sqlite_db, vec![1, 2, 3, 4, 5]);
        assert_eq!(unpacked.metadata.workspace_name, "Test Workspace");
    }

    #[test]
    fn test_compression() {
        let large_data = vec![0u8; 10000]; // 10KB of zeros (highly compressible)
        let (compressed, was_compressed) = maybe_compress(&large_data, 1024).unwrap();
        
        assert!(was_compressed);
        assert!(compressed.len() < large_data.len());

        let decompressed = decompress(&compressed, 100000).unwrap();
        assert_eq!(decompressed, large_data);
    }
}
