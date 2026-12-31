# Provenance

This independent Apache-2.0 distribution contains modified source from
[huggingface/hf-hub at 90ecc8b](https://github.com/huggingface/hf-hub/tree/90ecc8b43be43eab2dee73ca5d717c948b1db2d7)
and the resumable transfer work in
[yexiyue/hf-hub at 578450c](https://github.com/yexiyue/hf-hub/tree/578450c65e185e6ba28216d02a7a4072ead993c7).
The merge and both histories are retained. This is not an official Hugging Face release.

The changes cover explicit anonymous access, mirror metadata, HTTP/Xet range scheduling,
checkpoints, progress, pinned integrity verification, platform resolvers, blocking and
asynchronous verified downloads, packaging, tests and documentation. The standard API and
cache code are kept in this crate because the upstream cache lock, snapshot and Xet session
APIs are private. The original CLI and infrastructure are outside this distribution.
