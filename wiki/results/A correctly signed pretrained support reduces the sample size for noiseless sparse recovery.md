---
type: result
kind: theorem
summary: In noiseless sparse regression with a Gaussian design, correctly signed inherited coordinates reduce the sample-size cost, while missing or wrongly signed true coordinates and inherited false positives enter separately.
rigor: proved
provenance: published
source: "[[decleves2026statistical]]"
locator: "Theorem 1, Section 4.1"
assumes: ["[[Diagonal linear network (definition)]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Convergence to a global minimum that fits the data]]", "[[Pretrained predictor with vanishing layer imbalance]]", "[[Independent Gaussian design with variance one over the sample size]]", "[[Sparse linear target with Gaussian label noise]]"]
independent-of: [regime]
shows: ["[[Implicit bias]]"]
models: ["[[Diagonal linear network]]"]
review: draft
---

Consider [[Sparse linear target with Gaussian label noise|a sparse linear target]] and an [[Independent Gaussian design with variance one over the sample size|independent Gaussian design]] with no label noise, $\sigma = 0$. Let $\mathcal{S}_{\mathrm{init}} = \operatorname{supp}(\beta^0)$ be the support of the fixed pretrained predictor of [[Pretrained predictor with vanishing layer imbalance]], and define

$$F_0 := \mathcal{S}_{\mathrm{init}} \setminus \mathcal{S}^\star, \qquad \mathcal{M}_0 := \bigl(\mathcal{S}^\star \setminus \mathcal{S}_{\mathrm{init}}\bigr) \cup \bigl\{ j \in \mathcal{S}^\star \cap \mathcal{S}_{\mathrm{init}} : \operatorname{sign}(\beta_j^0) \neq \operatorname{sign}(\beta_j^\star) \bigr\} ,$$

with cardinalities $f_0 := |F_0|$, $r_0 := |\mathcal{M}_0|$ and $s := |\mathcal{S}^\star|$. For every $\delta \in (0, 1)$ there is a universal constant $C$ such that, if

$$n \ge C \bigl( s + f_0 + r_0 \log d + \log(1/\delta) \bigr) ,$$

then with probability at least $1 - \delta$:

1. the target predictor $\beta^\star$ is the unique minimizer of $\min_{\beta : X\beta = y} \mathcal{J}_{\beta^0}(\beta)$, where $\mathcal{J}_{\beta^0}$ is the leading penalty of [[The leading implicit bias of fine-tuning depends on the signed support of the pretrained predictor]];
2. $\lim_{\mu \to 0} \beta^\mu_\infty = \beta^\star$, where $\beta^\mu_\infty$ is the interpolator reached by the gradient flow of [[Pretrained predictor with vanishing layer imbalance]] at imbalance $\mu$.

> [!notation]
> - $F_0$ — the inherited false positive coordinates: coordinates in the pretrained support but not in the target support.
> - $f_0$ — the number of inherited false positive coordinates, $f_0 = |F_0|$.
> - $\mathcal{M}_0$ — the true coordinates missing from the pretrained support or inherited with the wrong sign.
> - $r_0$ — the number of coordinates in $\mathcal{M}_0$, missing or wrongly signed true coordinates.
> - $C$ — a universal constant in the sample-size threshold.
> - $\delta$ — the probability with which the guarantee may fail.

```quote
#### Theorem 1 (Noiseless recovery) .

Let $\delta\in(0,1)$ and $\sigma=0$. There exists a universal constant $C$ such that if

$$\textstyle n\geq C\big(s+f_{0}+m\log\!\left(d\right)+\ln(1/\delta)\big),$$

then with probability at least $1-\delta$:

- 1.

$\beta^{\star}$ is the unique minimizer of
$\min_{\beta:\,\mathbf{X}\beta=\mathbf{y}}R_{\beta^{0}}(\beta)$;

- 2.

$\lim_{\mu\to 0}\beta_{\infty}^{\mu}=\beta^{\star}$.
```

## Proof

In [[decleves2026statistical]], Appendix A.4 proves the theorem by first applying Theorem 5 of Mansour and Saab (2017) to derive from the sample-size condition an $\ell_1$ cone inequality on the kernel of $X$ that bounds the coordinates in $\mathcal{M}_0$ by the complement of $\mathcal{S}_{\mathrm{init}} \cup \mathcal{S}^\star$, which makes $\beta^\star$ the unique minimizer of the leading penalty among interpolants, and then applying the limit of the leading implicit bias in Proposition 2 to the gradient-flow endpoints.

## Remarks

- The bound separates the roles of the inherited support and its signs. Correctly signed true coordinates already in $\mathcal{S}_{\mathrm{init}}$ avoid the logarithmic factor $r_0 \log d$, while $r_0$ counts both missing true coordinates and inherited true coordinates with the wrong sign. The term $s + f_0$ is the size of the union $\mathcal{S}^\star \cup \mathcal{S}_{\mathrm{init}}$, the dimension cost of fitting on both supports ([[decleves2026statistical]], Section 4.1).
- Inherited false positives enter the bound through $f_0$ and are not discouraged by the leading penalty when their signs are preserved; the theorem therefore allows them to remain ([[decleves2026statistical]], Sections 4.1 and 4.2).
- The theorem is noiseless. With noisy labels, the source says the terminal interpolant overfits and turns to early stopping along the trajectory ([[decleves2026statistical]], Section 4.2).
- The source writes the missing-or-wrongly-signed set as `R_{0}`, its size as `m`, and the inherited false-positive count as `f_{0}`; this note writes $\mathcal{M}_0$, $r_0$ and $f_0$, because the wiki reserves $m$ for the width and $R$ for the risk.
