---
type: assumption
summary: The true feature space is not orthogonal to the in-distribution subspace nor to its orthogonal complement.
axis: [data, target]
source: "[[kumar2022fine]]"
locator: "Theorem A.8"
review: draft
---

With $\mathcal{R}^\star$ the row space of the true extractor $\Phi^\star$ and $\mathcal{S}$ the in-distribution subspace, both

$$\cos\theta_{\max}(\mathcal{R}^\star,\mathcal{S})>0 \qquad \text{and} \qquad \cos\theta_{\max}(\mathcal{R}^\star,\mathcal{S}^\perp)>0 .$$

```quote
The non-degeneracy conditions are similar to Section 3.2—we require that the training data cannot be exactly in the same direction or orthogonal to the pretrained features, formally that $\cos\theta_{\mathsf{max}}(R_{*},S)$ and $\cos\theta_{\mathsf{max}}(R_{*},S^{\perp})$ are not $0$ where $R_{*}=\mbox{rowspace}(B_{\star})$.
```

> [!notation]
> - $\theta_{\max}$ — the largest principal angle.
> - $\mathcal{R}^\star$ — the row space of the true feature extractor.
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\Phi^\star$ — the true feature extractor.

## Remarks

- The source writes the true row space as `R_*` and the subspace as `S`. This note writes them calligraphically, as subspaces.
- The condition forbids the degenerate cases in which the true features point exactly along the data or exactly away from it. The source notes that it holds with probability one when the subspaces are drawn at random, and proves this in Lemma A.16.