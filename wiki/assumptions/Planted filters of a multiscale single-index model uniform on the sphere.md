---
type: assumption
summary: The planted filters of a multiscale single-index model are independent uniform draws from the unit sphere, so that no entry of a filter is large.
axis: target
source: "[[bruna2026multiscale]]"
locator: "Assumption 2.3 and the paragraph after it"
models: ["[[Multiscale single-index model]]"]
review: draft
---

The planted filters $u^{(1)}, \dots, u^{(L)}$ of a [[Multiscale single-index model (definition)|multiscale single-index model]] are independent and uniform on the unit sphere of $\mathbb{R}^s$, and independent of the inputs. With high probability they are then **delocalized**: the largest entry of each is at most of the order of $\sqrt{\log(s)/s}$.

```quote
The planted directions are delocalized, in the sense that $\left\|\theta_{k}\right\|_{\infty}\leq C_{\infty}\sqrt{\log(d)/d}$ and $\|\theta_{k}\|_{p}\leq C_{p}d^{1/p-1/2}$ for each $p>2$ and for all $k\in[K]$.

For $\theta_{k}\sim_{\rm iid}{\rm Unif}(S^{d-1})$, these bounds hold with high probability, and the displayed powers are the typical scales. We will adopt this uniform prior by default in our population analysis.
```

## Remarks

- The proofs use the delocalization. A sum of many terms, none of them large, is close to a Gaussian variable, so the input of each level behaves almost as if it were Gaussian.
- A target whose filters have a few large entries is not covered. [[dai2026multiscale]] note that when the filter of the upper level has a bounded number of non-zero entries the target is a [[Multi-index models|multi-index model]], for which other guarantees exist (Section 3.1).
