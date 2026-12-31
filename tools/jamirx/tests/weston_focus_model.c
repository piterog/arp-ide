#include "weston_guard.h"

#include <assert.h>
#include <stddef.h>

struct weston_compositor;
int wet_module_init(struct weston_compositor *ec, int *argc, char *argv[]);

static const jx_guard_identity target = {1, 2, 3, 4, 5};

static void check_initialization(void)
{
    jx_guard guard;
    const unsigned int mask = 1u << JX_GUARD_POINTER;
    const jx_guard_identity invalid[] = {
        {0, 2, 3, 4, 5},
        {1, 0, 3, 4, 5},
        {1, 2, 0, 4, 5},
        {1, 2, 3, 0, 5},
        {1, 2, 3, 4, 0},
    };
    for (size_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
        assert(jx_guard_init(&guard, invalid[i], mask) == JX_GUARD_DENIED);
    }
    assert(jx_guard_init(&guard, target, 0) == JX_GUARD_DENIED);
    assert(jx_guard_init(&guard, target, mask | 1u) == JX_GUARD_DENIED);
    assert(jx_guard_init(NULL, target, mask) == JX_GUARD_DENIED);
    jx_guard_cancel(NULL);
}

static void start(jx_guard *guard)
{
    assert(jx_guard_init(guard, target, 1u << JX_GUARD_POINTER) ==
           JX_GUARD_SYNTHETIC_MATCH);
}

static void pending(jx_guard *guard)
{
    start(guard);
    assert(jx_guard_observe(guard, 1, target, JX_GUARD_POINTER, 1, 7) ==
           JX_GUARD_SYNTHETIC_MATCH);
}

static void check_identity(void)
{
    const jx_guard_identity mismatches[] = {
        {9, 2, 3, 4, 5},
        {1, 9, 3, 4, 5},
        {1, 2, 9, 4, 5},
        {1, 2, 3, 9, 5},
        {1, 2, 3, 4, 9},
    };
    jx_guard guard;
    for (size_t i = 0; i < sizeof mismatches / sizeof mismatches[0]; ++i) {
        start(&guard);
        assert(jx_guard_observe(&guard, 1, mismatches[i], JX_GUARD_POINTER, 1, 7) ==
               JX_GUARD_DENIED);
        pending(&guard);
        assert(jx_guard_decide(&guard, 2, mismatches[i], JX_GUARD_POINTER, 1, 7) ==
               JX_GUARD_DENIED);
        assert(jx_guard_observe(&guard, 3, target, JX_GUARD_POINTER, 1, 7) ==
               JX_GUARD_DENIED);
    }
}

static void check_generation(void)
{
    jx_guard guard;
    assert(jx_guard_observe(NULL, 1, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);
    assert(jx_guard_decide(NULL, 2, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);
    start(&guard);
    assert(jx_guard_observe(&guard, 1, target, JX_GUARD_POINTER, 1, 0) == JX_GUARD_DENIED);
    pending(&guard);
    assert(jx_guard_decide(&guard, 2, target, JX_GUARD_POINTER, 1, 0) == JX_GUARD_DENIED);

    /* The caller supplies both generations. This simulates focus loss and
     * return without establishing that a real compositor race was detected. */
    pending(&guard);
    assert(jx_guard_decide(&guard, 2, target, JX_GUARD_POINTER, 1, 8) == JX_GUARD_DENIED);
    assert(jx_guard_observe(&guard, 3, target, JX_GUARD_POINTER, 1, 8) == JX_GUARD_DENIED);
}

static void check_matches(void)
{
    const jx_guard_event events[] = {JX_GUARD_POINTER, JX_GUARD_KEYBOARD, JX_GUARD_CAPTURE};
    jx_guard guard;
    for (size_t i = 0; i < sizeof events / sizeof events[0]; ++i) {
        const jx_guard_event event = events[i];
        assert(jx_guard_init(&guard, target, 1u << event) == JX_GUARD_SYNTHETIC_MATCH);
        assert(jx_guard_observe(&guard, 1, target, event, 1, 7) == JX_GUARD_SYNTHETIC_MATCH);
        assert(jx_guard_decide(&guard, 2, target, event, 1, 7) == JX_GUARD_SYNTHETIC_MATCH);
        assert(jx_guard_decide(&guard, 3, target, event, 1, 7) == JX_GUARD_DENIED);
    }
}

int main(void)
{
    jx_guard guard;
    check_initialization();
    check_identity();
    check_generation();
    check_matches();
    start(&guard);
    assert(jx_guard_observe(&guard, 1, target, JX_GUARD_POINTER, 0, 7) == JX_GUARD_DENIED);
    start(&guard);
    assert(jx_guard_observe(&guard, 1, target, JX_GUARD_KEYBOARD, 1, 7) == JX_GUARD_DENIED);
    start(&guard);
    assert(jx_guard_observe(&guard, 1, target, JX_GUARD_CAPTURE, 1, 7) == JX_GUARD_DENIED);
    start(&guard);
    assert(jx_guard_observe(&guard, 1, target, (jx_guard_event)99, 1, 7) == JX_GUARD_DENIED);

    pending(&guard);
    assert(jx_guard_decide(&guard, 1, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);
    pending(&guard);
    assert(jx_guard_decide(&guard, 3, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);
    pending(&guard);
    assert(jx_guard_decide(&guard, 2, target, JX_GUARD_POINTER, 0, 7) == JX_GUARD_DENIED);
    assert(jx_guard_observe(&guard, 3, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);
    pending(&guard);
    jx_guard_cancel(&guard);
    assert(jx_guard_decide(&guard, 2, target, JX_GUARD_POINTER, 1, 7) == JX_GUARD_DENIED);

    int argc = 0;
    char *argv[] = {NULL};
    assert(wet_module_init(NULL, NULL, NULL) == -1);
    assert(wet_module_init(NULL, &argc, argv) == -1);
    return 0;
}
