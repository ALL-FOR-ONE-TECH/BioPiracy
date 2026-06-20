# BIOCRYPT Security Analysis & Threat Model

This document specifies the cryptographic security model and bounds for the BIOCRYPT (DNASSF) secure storage framework.

## 1. Threat Model

We assume the standard **Dolev-Yao** threat model for the network and storage adversary:
1. **The adversary controls the network.** They can intercept, drop, modify, or replay any messages or files sent between endpoints.
2. **The adversary does not control the trusted endpoints.** The memory spaces of the encrypting and decrypting devices are protected from unauthorized access during execution.
3. **The primitives are secure.** We assume AES-256-GCM is an IND-CCA2 secure authenticated cipher and Curve25519 (X25519) provides computational Diffie-Hellman hardness.

### Assumed Capabilities
* **Full File System Access:** The adversary has total access to the encrypted `.dnassf` files resting on disks.
* **Chosen Ciphertext:** The adversary may submit arbitrary modified DNASSF payloads to the decrypting system to test for malleability or oracle behavior.
* **Partial Knowledge:** The adversary knows the general DNA structure and the FASTA/FASTQ headers (since metadata is public or highly predictable in public databases).

## 2. Cryptographic Hardness Bounds

### Authenticated Encryption (AES-GCM)
Because DNASSF uses **AES-256-GCM** with a full 128-bit authentication tag and randomly generated 96-bit nonces per chunk/file, it achieves **IND-CCA2** (Indistinguishability under Adaptive Chosen-Ciphertext Attack). 
Any bit flipped by the adversary in transit will invalidate the Galois authentication tag, resulting in immediate structural rejection prior to any plaintext data being rendered or operated upon by biological tools.

### Key Escrow (Age Protocol)
The Age scheme uses standard X25519 asymmetric exchange. Since an ephemeral X25519 key is rotated *per file*, a key compromised by physical access strictly limits exposure to that individual `(File)` scope; it yields zero information regarding `File N+1`.

## 3. Attack Surface mitigations

| Attack Vector | DNASSF Mitigation | Status |
| ------------- | ----------------- | ------ |
| Ciphertext Tampering | AES-GCM Authentication Tag rejection | Mitigated |
| Replay attacks | Unique randomly generated 96-bit AES Nonce | Mitigated |
| Memory Side-channel leaks | Rust `zeroize` enforces wiping of keys on drop | Mitigated |
| Plaintext Dictionary attack| Two-bit compression disrupts standard genome text signatures prior to AES | Mitigated |

*Document compiled as requested by peer-review revisions (v8.0).*
