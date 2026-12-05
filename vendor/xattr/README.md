# GPUI compatibility patch

This is the source of xattr 0.2.3, published under the included MIT and Apache
licenses. The only source change uses ENODATA for a missing extended attribute
on Linux and Android. On Linux, newer libc releases removed the ENOATTR alias.

This dependency is pulled in by the published GPUI 0.2.2 dependency chain.
See [Zed issue #67211](https://github.com/zed-industries/zed/issues/67211).
