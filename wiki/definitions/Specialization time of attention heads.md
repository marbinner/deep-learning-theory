---
type: definition
kind: quantity
summary: The first time in training at which two attention heads differ in their overlaps with the hidden directions by more than a fixed threshold.
source: "[[sagitova2026specialization]]"
locator: "Conjecture III.1"
uses: ["[[Overlaps of attention heads with hidden directions]]"]
review: draft
---

Fix a small threshold $\delta>0$ that does not depend on the token dimension. The **specialization time** $\tau_{\mathrm s}$ is the first time $\tau$ at which there are two heads $h,h'$ with $\lVert q_h(\tau)-q_{h'}(\tau)\rVert_2>\delta$, where $q_h$ is the vector of overlaps of head $h$ with the hidden directions. Before it the heads are **unspecialized**: up to $\delta$, they are copies of each other as far as the hidden directions are concerned.

```quote
Define $\tau^{\mathrm{s}}$ as the first time $\tau$ such that there are some $h,h^{\prime}$ such that the heads are specialized $||m_{h}-m_{h^{\prime}}||_{2}>\delta$.
```

> [!notation]
> - $\delta$ — the threshold on the distance between two heads.
> - $\tau$ — effective training time: the learning rate times the number of steps.
> - $\tau_{\mathrm s}$ — the specialization time.
> - $q_h$ — the vector of overlaps of head $h$ with the hidden directions.
> - $h$ — the index of a head.

## Remarks

- The definition compares what the heads attend to in the data model. It does not say that the heads make different predictions, or that removing one of them would raise the loss.
