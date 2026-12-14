---
type: definition
kind: property
summary: An initialization in which the composite map of a deep linear network has the singular vectors of the training data and one small singular value on every mode.
axis: initialization
source: "[[lampinen2019analytic]]"
locator: "Section 3.1"
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L = 2$ and hidden width $m$ have [[whitened inputs]], and let $u_\alpha$ and $v_\alpha$ for $\alpha = 1, \dots, \min(c,d)$ be the singular vectors of its [[input-output correlation matrix]] $C$, ordered by decreasing singular value. The network has a **training-aligned initialization** with initial strength $\rho_0 > 0$ if its composite map is

$$W^{(2)} W^{(1)} = \rho_0 \sum_{\alpha=1}^{\min(m,c,d)} u_\alpha v_\alpha^\top .$$

The composite map has $\min(m,c,d)$ modes, every one of them starts with the same strength $\rho_0$, and their singular vectors are the corresponding singular vectors of the training data.

```quote
Thus we also consider a special class of training aligned (TA) initial conditions in which ${\bf{W}^{21}}$ and ${\bf{W}^{32}}$ are chosen such that the composite map ${\bf W}={\bf{W}^{32}}{\bf{W}^{21}}$ has an SVD $\bf W=\epsilon{{\bf\hat{U}}}{{\bf\hat{V}}}^{T}$. That is, the TA network (henceforth referred to simply as the TA) has the same singular vectors as the training data covariance ${\bf\Sigma}^{31}$, but has all singular values equal to $\epsilon$.
```

> [!notation]
> - $\rho_0$ — the common strength of the modes at a training-aligned initialization: the singular value that the composite map has on every mode.

## Remarks

- The initialization is a property of the composite map, not of the two weight matrices separately: any factorization of that map is allowed.
- The source writes the initial value with a letter it also uses for other small quantities; it is the strength $\rho_0$ here.
- The singular values of the composite map follow the exact learning curve of Equation (9) of the source, which Saxe et al. derived for initializations aligned with the singular vectors of the data; the source uses the training-aligned solution as an approximation to learning from a random initialization, which has to align its singular vectors first.
