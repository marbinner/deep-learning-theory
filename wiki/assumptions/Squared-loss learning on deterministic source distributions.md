---
type: assumption
summary: "Each source distribution labels inputs deterministically by a target concept whose values are plus or minus one, and the learning error is squared loss."
axis: [target, objective]
source: "[[karchmer2025power]]"
locator: "Section 3.2 and Theorem 3.3"
review: draft
---

Each source distribution draws unlabeled inputs from an input distribution and labels each input deterministically by a target concept from a class into $\{-1,1\}$. The learning algorithm is required to achieve small expected squared loss against these labels, while the random-feature approximation in the conclusion is measured by 0-1 loss.

```quote
Let $\mathcal{F}$ be a class of target concepts $f:X\rightarrow\{\pm 1\}$. Let $\mathcal{D}_{f,\rho}\in\mathcal{D}_{\mathcal{F}}=\{\mathcal{D}_{f,\rho}:f\in\mathcal{F},\rho\in\Delta(X)\}$ be a source distribution which samples unlabeled data $x$ in a domain $X$, according to an example distribution $\rho$, and labels the data according to some $f\in\mathcal{F}$. [...] distribution-free $\epsilon$-accuracy on ${\mathcal{D}_{f,\rho}}$ is measured with respect to some loss function $\ell^{\rho}$. Let $\ell^{\rho}_{\mathrm{sq}}(\hat{y},y)=\frac{1}{2}(\hat{y}-y)^{2}$. Let $\ell^{\rho}_{01}(\hat{y},y)=\mathbf{1}[\hat{y}\neq y].$
```

## Remarks

- The source writes the target class as $\mathcal{F}$ and the input distribution as the source's `rho`; this note describes them in words so that the gradient precision keeps its meaning in the statements of [[karchmer2025power]].
- This condition restricts the target (deterministic binary target concepts) and the objective (squared loss) of the distribution-free main theorem of [[karchmer2025power]] (Theorem 3.3).
