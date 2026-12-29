// Linux x86_64 only. Test the actual demo programs and their descendants.
// A local pipe or socketpair between parent and child is still permitted.
#include <errno.h>
#include <linux/filter.h>
#include <linux/seccomp.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <unistd.h>

#define DENY(n) BPF_JUMP(BPF_JMP|BPF_JEQ|BPF_K, SYS_##n, 0, 1), \
                BPF_STMT(BPF_RET|BPF_K, action)

int main(int argc, char **argv) {
    if (argc < 3) return 2;
    const int strict = strcmp(argv[1], "--strict") == 0;
    if (!strict && strcmp(argv[1], "--unavailable") != 0) return 2;
    const unsigned int action = strict ? SECCOMP_RET_KILL_PROCESS :
                                        (SECCOMP_RET_ERRNO | EAFNOSUPPORT);
    struct sock_filter filters[] = {
        BPF_STMT(BPF_LD|BPF_W|BPF_ABS, offsetof(struct seccomp_data, nr)),
        DENY(socket), DENY(connect), DENY(bind), DENY(listen),
        DENY(accept), DENY(accept4), DENY(sendto), DENY(sendmsg), DENY(sendmmsg),
        DENY(io_uring_setup),
        BPF_STMT(BPF_RET|BPF_K, SECCOMP_RET_ALLOW)
    };
    struct sock_fprog program = {sizeof(filters) / sizeof(filters[0]), filters};
    struct rlimit size = {0, 0};
    if (setrlimit(RLIMIT_CORE, &size) || prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) ||
        prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, &program)) {
        perror("seccomp");
        return 1;
    }
    if (!strict) {
        // Verify the filter before starting the host. No connect or data.
        int fd = socket(AF_INET, SOCK_STREAM, 0);
        if (fd >= 0 || errno != EAFNOSUPPORT) return 1;
    }
    execvp(argv[2], argv + 2);
    perror("execvp");
    return 1;
}
