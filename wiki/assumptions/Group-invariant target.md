---
type: assumption
summary: The target function does not change under every transformation of a group that acts on the input space.
axis: target
source: "[[bietti2021sample]]"
locator: "Section 3, assumption (A3)"
review: draft
---

A group $G$ acts on the input space, and the target function $f^\star$ is **$G$-invariant**: for every transformation $\tau \in G$ and every input $x$,

$$f^\star(\tau \cdot x) = f^\star(x).$$

An estimator whose hypothesis class contains only $G$-invariant functions therefore contains the target.

```quote
In this section, we describe our setup and provide some background on harmonic decompositions on the sphere, and how these are affected by invariance. [...] - (A3) invariance: $f^{*}$ is $G$-invariant.
```

> [!notation]
> - $\tau$ — a transformation of the group $G$ acting on the inputs.
> - $G$ — the group of transformations acting on the input space.
> - $\mathcal{M}$ — the input manifold: the space the inputs lie on.

## Remarks

- The source states the condition in one line among its four assumptions (A1–A4) of Section 3; the group there is a subgroup of the permutations of $d$ coordinates acting on the sphere, but the condition itself is stated for any group acting on the input space.
- [[tahmasebi2023exact]] assumes the same: its hypothesis class $\mathcal{F} \subseteq L^2_{\mathrm{inv}}(\mathcal{M}, G)$ contains only $G$-invariant functions and the target $f^\star$ is one of them, for a compact Lie group acting on a compact manifold.
- [[Exact invariance in distribution]] is a condition on the distribution of the inputs, not on the target: an augmentation distribution that leaves the input law unchanged. The two conditions answer different questions and can hold separately.
- The condition says nothing about how the target attains the symmetry: a target can be exactly invariant yet have no smooth structure, or be the orbit average of a smoother function.
- [[Approximate invariance in Wasserstein distance]] relaxes the condition to an invariance that holds only in distribution and only approximately.