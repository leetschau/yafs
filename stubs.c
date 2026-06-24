/* Stubs for glibc 2.39 weak symbols referenced by Rust std's process spawning.
 * By providing local definitions, the linker drops the GLIBC_2.39 version
 * requirement, making the binary compatible with glibc >= 2.34 (Ubuntu 22.04+).
 * These are only called as fallbacks; returning -1 (error) makes std use
 * the traditional fork/exec path instead. */
int pidfd_getpid(int pidfd) {
    (void)pidfd;
    return -1;
}

int pidfd_spawnp(void) {
    return -1;
}
