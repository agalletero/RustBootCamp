/* kernel/minimal.bpf.c
 * Programa eBPF que trackea syscalls openat
 */
#include <vmlinux.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>
#include <bpf/bpf_core_read.h>

#define MAX_FILENAME_LEN 256

/* Estructura del evento */
struct event {
    u32 pid;
    u32 uid;
    u32 gid;
    u64 timestamp;
    char comm[16];
    char filename[MAX_FILENAME_LEN];
};

/* Ring buffer mapa */
struct {
    __uint(type, BPF_MAP_TYPE_RINGBUF);
    __uint(max_entries, 1 << 20); /* 1MB */
} rb SEC(".maps");

/* Hook: sys_enter_openat */
SEC("tp/syscalls/sys_enter_openat")
int trace_enter_openat(struct trace_event_raw_sys_enter *ctx)
{
    struct event *e;

    e = bpf_ringbuf_reserve(&rb, sizeof(*e), 0);
    if (!e)
        return 0;

    u64 id = bpf_get_current_pid_tgid();
    e->pid = id >> 32;
    u64 ugid = bpf_get_current_uid_gid();
    e->uid = ugid & 0xFFFFFFFF;
    e->gid = ugid >> 32;
    e->timestamp = bpf_ktime_get_ns();

    bpf_get_current_comm(&e->comm, sizeof(e->comm));

    const char *filename = (const char *)ctx->args[1];
    bpf_probe_read_user_str(&e->filename, sizeof(e->filename), filename);

    bpf_ringbuf_submit(e, 0);
    return 0;
}

char LICENSE[] SEC("license") = "GPL";
