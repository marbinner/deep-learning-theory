---
type: definition
kind: object
summary: A short-term memory task with no cue input, in which a recurrent network starts from a state, outputs zero through a delay and then one through a response window.
axis: [data, target]
source: "[[kurtkaya2025dynamical]]"
locator: "Section 3.1 and Section S3.2.1"
review: draft
---

A **delayed activation task** is a short-term memory task for a recurrent network with no external input during the trial. The network starts from a chosen initial state, must withhold its response through a delay window, and then must produce a response through a reaction window; the source also considers an optional post-reaction window in which the target returns to zero ([[kurtkaya2025dynamical]], Sections 3.1 and S3.2.1).

```quote
In this task, the network is initialized to a particular state, which is randomly selected in the state space (Methods), and has to withhold its response ($\hat{o}(t)=0$) for a $T_{\rm delay}$ time window. Afterwards, the network is forced to output a response ($\hat{o}(t)=1$) for $T_{\rm resp}$ time window.
```

## Remarks

- The source describes the task as isolating the memory component by assuming cue processing has already occurred, with input zero throughout the trial (Section S3.2.1).
- The delayed activation task is used with rank-two and full-rank recurrent networks; the delayed cue-discrimination task adds a cue and two output channels ([[kurtkaya2025dynamical]], Section S3.2).
