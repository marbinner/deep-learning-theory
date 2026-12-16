---
type: definition
kind: object
summary: A short-term memory task with a cue, a delay, a reaction period and an optional post-reaction period, in which a network reports which of two cues occurred.
axis: [data, target]
source: "[[kurtkaya2025dynamical]]"
locator: "Section 3.2 and Section S3.2.2"
review: draft
---

A **delayed cue-discrimination task** is a short-term memory task with two input channels and two output channels. A cue period presents one of two cues, a delay period follows, a reaction period requires the output that matches the cue, and an optional post-reaction period requires zero output after the reaction ([[kurtkaya2025dynamical]], Sections 3.2 and S3.2.2).

```quote
In contrast to the delayed activation task, the delayed cue-discrimination task involves two input channels and two output channels. It consists of four distinct periods: the cue period $(T_{\rm in})$, delay period $(T_{\rm delay})$, reaction period $(T_{\rm resp})$, and an optional post-reaction period $(T_{\rm post})$. This task allows us to investigate both stimulus processing and memory components simultaneously.
[...]
This task requires the model to process the cue presented during the cue period, maintain it through the delay period, and then generate the appropriate response during the reaction period. The optional post-reaction period allows for additional investigation into how the network dynamics stabilize after completing the required response.
```

## Remarks

- The cue is one-hot on the two input channels during the cue period and zero elsewhere, and the target reproduces the cue during the reaction period and is zero elsewhere (Section S3.2.2).
- The source contrasts it with the delayed activation task, which removes the cue period and leaves the input zero throughout the trial.
