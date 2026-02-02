/* Wrapper para headers del kernel Linux */
#ifndef WRAPPER_H
#define WRAPPER_H

#include <linux/perf_event.h>
#include <linux/hw_breakpoint.h>
#include <sys/syscall.h>
#include <sys/ioctl.h>
#include <unistd.h>
#include <fcntl.h>

/* Wrapper para syscall perf_event_open */
static inline int sys_perf_event_open(struct perf_event_attr *attr,
                                      pid_t pid, int cpu, int group_fd,
                                      unsigned long flags) {
    return syscall(__NR_perf_event_open, attr, pid, cpu, group_fd, flags);
}

#endif /* WRAPPER_H */
