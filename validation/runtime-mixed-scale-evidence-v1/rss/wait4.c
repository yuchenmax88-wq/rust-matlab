#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>
int main(int argc, char **argv) {
    if (argc < 2) return 64;
    pid_t pid = fork();
    if (pid < 0) { perror("fork"); return 71; }
    if (!pid) { execv(argv[1], argv+1); perror("execv"); _exit(127); }
    int status; struct rusage u;
    while (wait4(pid,&status,0,&u) < 0) {
        if (errno == EINTR) continue;
        perror("wait4"); return 71;
    }
    int rc = WIFEXITED(status) ? WEXITSTATUS(status) : 128+WTERMSIG(status);
    fprintf(stderr,"C7C_WAIT4|exit=%d|maxrss_kib=%ld|minflt=%ld|majflt=%ld\n",
        rc,u.ru_maxrss,u.ru_minflt,u.ru_majflt);
    return rc;
}
