---
type: definition
kind: object
axis: objective
summary: The score matching objective with the trace of the Jacobian replaced by the product of the Jacobian of the score with a random projection vector.
source: "[[song2020sliced]]"
locator: "Section 3.1, Eq. (5)"
uses: ["[[Score function]]", "[[Score matching objective]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **sliced score matching objective** is

$$J_{\mathrm{s}}(\theta; \nu) := \mathbb{E}_{v\sim\nu}\mathbb{E}_{x\sim\mathcal{D}}\left[v^\top \nabla_x r_\theta(x)\, v + \frac{1}{2}\left(v^\top r_\theta(x)\right)^2\right],$$

where $v$ is a random projection vector drawn independently of the data from a distribution $\nu$.

```quote
To eliminate the dependence of $L(\theta;p_v)$ on $s_d(x)$, we use integration by parts as in score matching [...]. Defining

$$J(\theta;p_v)\triangleq\mathbb{E}_{p_v}\mathbb{E}_{p_d}\big[v^{\intercal}\nabla_x s_m(x;\theta)v+\frac{1}{2}\left(v^{\intercal}s_m(x;\theta)\right)^{2}\big],$$

the equivalence is summarized in the following theorem.
```

> [!notation]
> - $J_{\mathrm{s}}(\theta; \nu)$ — the sliced score matching objective.
> - $v$ — a projection vector.
> - $\nu$ — the distribution of the projection vectors.

## Remarks

- The source writes the objective as `J(θ;p_v)`, the projection vector as `v` in bold and its distribution as `p_v`; this note writes $J_{\mathrm{s}}(\theta;\nu)$, $v$ and $\nu$, because $J$ is the score matching objective of [[Score matching objective]] and $p$ is the number of parameters in this wiki.
- The term $v^\top \nabla_x r_\theta(x)\,v$ is the product of the model score's Jacobian with one projection vector, which takes two gradient operations, instead of the $d+1$ that the trace needs ([[song2020sliced]], Section 3.1).
- The source also defines the projected Fisher divergence, whose equality with this objective up to a constant is [[The sliced score matching objective equals the projected Fisher divergence]]. That theorem's conditions on the projection vectors, a finite second moment and a positive definite covariance, are [[Projection vectors with a positive definite second moment]]; this definition itself imposes none, and the source states the two conditions where it first says that the objective replaces the Fisher divergence (Section 3.1).