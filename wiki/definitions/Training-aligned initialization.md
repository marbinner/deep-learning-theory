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

> [!notation]
> - $\rho_0$ — the common strength of the modes at a training-aligned initialization: the singular value that the composite map has on every mode.

## Remarks

- The initialization is a property of the composite map, not of the two weight matrices separately: any factorization of that map is allowed.
- The source writes the initial value with a letter it also uses for other small quantities; it is the strength $\rho_0$ here.
- Learning from such an initialization follows the same exact curve as learning from a decoupled initialization, and the source uses it as an approximation to learning from a small random initialization, which has to align its singular vectors first.
