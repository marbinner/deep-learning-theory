---
type: definition
kind: object
axis: target
summary: A task in which a clean image is recovered from a degraded observation, with a task-dependent data term measuring fidelity to the observation.
source: "[[ulyanov2020deep]]"
locator: "Section 2, Eq. (1)"
review: draft
---

An **image restoration task** is specified by a degraded image $x_0$ obtained from an unknown clean image $x$, and a task-dependent data term $E(x; x_0)$ that measures how well a candidate image agrees with the observation. In image restoration one chooses an image to minimize that data term, optionally together with an explicit regularizer $Q(x)$:

$$\min_x E(x; x_0) + Q(x).$$

The source lists denoising, super-resolution and inpainting as tasks of this form, with the observed image $x_0$ noisy, low-resolution or occluded respectively.

```quote
where $E(x;x_{0})$ is a task-dependent data term, $x_{0}$ is the noisy/low-resolution/occluded image, and $R(x)$ is a regularizer.
[...]
Rather than working with distributions explicitly, we formulate such tasks as energy minimization problems of the type
```

> [!notation]
> - $x_0$ — the degraded observation of an image: the noisy, low-resolution or occluded image from which a clean image is restored.
> - $Q$ — the explicit regularizer of an image restoration problem: the penalty on the candidate image beyond the data term, which the deep image prior removes.
> - $E$ — the task-dependent data term: the fidelity of a candidate image to the observation $x_0$.

## Remarks

- The source calls the task-dependent term the *data term*; it belongs to the target part of the setup because it fixes the task and the degradation. The source writes the explicit regularizer `R(x)`; this note writes it $Q(x)$ because $R$ is the risk in this wiki.
- The deep image prior drops the explicit regularizer and replaces it with the reparametrization of the image by an untrained network ([[Deep image prior (definition)]]).
