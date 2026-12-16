---
type: assumption
summary: The labels in both source and target distributions are given exactly by the same linear function of the input.
axis: target
source: "[[lee2022surgical]]"
locator: "Appendix A.2, Defining the label distribution"
review: draft
---

There are a readout vector $v_\star$ and first-layer matrix $W_\star$ such that the label is $y = v_\star^\top W_\star x$ for both the source and the target distributions, with no noise. Let $w_\star = W_\star^\top v_\star$ be the linear target direction.

> [!notation]
> - $v_\star$ — the readout vector of the linear target.
> - $w_\star$ — the linear target direction, $W_\star^\top v_\star$.

```quote
We assume that $P(y\mid x)$ is the same in both the source and the target.
That is, we assume there exists some $v_{*},B_{*}$ such that $y=v_{*}^{\top}B_{*}x$ for both $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$.
Let $w_{*}=B_{*}^{\top}v_{*}$.
```

## Remarks

- The source writes the first-layer matrix as `B_*`; this note writes it as $W_\star$ to follow the wiki's first-layer notation.
- This is the source's label-preserving condition for Theorem 1: the target distribution changes the inputs but keeps the same linear map from input to label. It is a different label-preserving condition from the invertible input perturbation of Section 3.1, which keeps the label paired with the transformed input rather than assuming a fixed linear conditional map.
- This condition is used in [[First-layer tuning beats full fine-tuning with a small target sample under gradient flow]].
