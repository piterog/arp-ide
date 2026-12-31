#include "weston_guard.h"

#include <limits.h>
#include <stddef.h>
#include <stdint.h>

#define JX_ALLOWED_MASK ((1u << JX_GUARD_POINTER) | \
                         (1u << JX_GUARD_KEYBOARD) | \
                         (1u << JX_GUARD_CAPTURE))

static int identity_valid(jx_guard_identity id)
{
    return id.run != 0 && id.client != 0 && id.surface != 0 &&
           id.surface_cycle != 0 && id.seat != 0;
}

static int identity_equal(jx_guard_identity a, jx_guard_identity b)
{
    return a.run == b.run && a.client == b.client &&
           a.surface == b.surface && a.surface_cycle == b.surface_cycle &&
           a.seat == b.seat;
}

static int event_allowed(const jx_guard *guard, jx_guard_event event)
{
    switch (event) {
    case JX_GUARD_POINTER:
    case JX_GUARD_KEYBOARD:
    case JX_GUARD_CAPTURE:
        return (guard->event_mask & (1u << (unsigned int)event)) != 0;
    default:
        return 0;
    }
}

void jx_guard_cancel(jx_guard *guard)
{
    if (guard != NULL) {
        guard->active = 0;
        guard->observed_event = 0;
        guard->focus_generation = 0;
    }
}

jx_guard_result jx_guard_init(jx_guard *guard, jx_guard_identity expected,
                              unsigned int event_mask)
{
    if (guard == NULL) {
        return JX_GUARD_DENIED;
    }
    guard->expected = expected;
    guard->sequence = 0;
    guard->event_mask = event_mask;
    guard->active = 0;
    guard->observed_event = 0;
    guard->focus_generation = 0;
    if (!identity_valid(expected) || event_mask == 0 ||
        (event_mask & ~JX_ALLOWED_MASK) != 0) {
        return JX_GUARD_DENIED;
    }
    guard->active = 1;
    return JX_GUARD_SYNTHETIC_MATCH;
}

static int step(jx_guard *guard, uint64_t sequence,
                jx_guard_identity observed, jx_guard_event event)
{
    if (guard == NULL) {
        return 0;
    }
    if (guard->active != 1 || guard->sequence == UINT64_MAX ||
        sequence != guard->sequence + 1 ||
        !identity_equal(guard->expected, observed) ||
        !event_allowed(guard, event)) {
        jx_guard_cancel(guard);
        return 0;
    }
    guard->sequence = sequence;
    return 1;
}

jx_guard_result jx_guard_observe(jx_guard *guard, uint64_t sequence,
                                 jx_guard_identity observed,
                                 jx_guard_event event, int focused,
                                 uint64_t focus_generation)
{
    if (!step(guard, sequence, observed, event)) {
        return JX_GUARD_DENIED;
    }
    if (focused != 1 || focus_generation == 0 || guard->observed_event != 0) {
        jx_guard_cancel(guard);
        return JX_GUARD_DENIED;
    }
    guard->observed_event = (unsigned int)event;
    guard->focus_generation = focus_generation;
    return JX_GUARD_SYNTHETIC_MATCH;
}

jx_guard_result jx_guard_decide(jx_guard *guard, uint64_t sequence,
                                jx_guard_identity observed,
                                jx_guard_event event, int focused,
                                uint64_t focus_generation)
{
    if (!step(guard, sequence, observed, event)) {
        return JX_GUARD_DENIED;
    }
    if (focused != 1 || focus_generation == 0 ||
        guard->focus_generation != focus_generation ||
        guard->observed_event != (unsigned int)event) {
        jx_guard_cancel(guard);
        return JX_GUARD_DENIED;
    }
    guard->observed_event = 0;
    guard->focus_generation = 0;
    return JX_GUARD_SYNTHETIC_MATCH;
}

/* Explicitly refuse operational loading; no compositor hooks are installed. */
struct weston_compositor;
int wet_module_init(struct weston_compositor *ec, int *argc, char *argv[])
{
    (void)ec;
    (void)argc;
    (void)argv;
    return -1;
}
