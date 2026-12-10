---
type: assumption
summary: The pretrained features are not orthogonal to the directions outside the span of the training data.
axis: [data, initialization]
source: "[[kumar2022fine]]"
locator: "Theorem 3.3"
review: draft
---

With $\mathcal{R}_0$ the row space of the pretrained extractor $\Phi_0$ and $\mathcal{S}$ the row space of the training inputs,

$$\cos\theta_{\max}(\mathcal{R}_0,\mathcal{S}^\perp)>0 .$$

the pretrained features have a component in the directions that the training data do not span.

```quote
If $\cos\theta_{\mathsf{max}}(R_{0},S^{\perp})>0$, then for all time steps $t$, the OOD error of the fine-tuning iterates $({B_{\mathsf{ft}}}(t),{v_{\mathsf{ft}}}(t))$ is lower bounded:
```

> [!notation]
> - $\theta_{\max}$ — the largest principal angle.
> - $\mathcal{R}_0$ — the row space of the pretrained feature extractor.
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\Phi_0$ — the pretrained feature extractor.

## Remarks

- The source writes the pretrained row space as `R_0`. This note writes it calligraphically, as a subspace.
- The condition is what makes feature distortion visible out of distribution: the extractor has something to distort in a direction where the training data cannot correct it.