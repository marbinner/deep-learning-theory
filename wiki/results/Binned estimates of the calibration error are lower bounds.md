---
type: result
summary: For a fixed partition and a convex distance, the binned estimate of the expected miscalibration converges almost surely to a limit at most the true value.
rigor: proved
kind: theorem
provenance: published
source: "[[vaicenavicius2019evaluating]]"
locator: "Theorem 2, Section 4.1"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Sample size tending to infinity]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
quantity: ["[[Expected miscalibration]]"]
uses: ["[[Expected calibration error]]", "[[Calibration function]]"]
about: ["[[Calibration]]"]
review: draft
---

Let $g$ be a probabilistic classifier, let $\varrho \colon \Delta_{C-1} \times \Delta_{C-1} \to [0, \infty)$ be a continuous convex distance between distributions over the classes, and let $\Phi$ be a finite partition of a set $A \subseteq \Delta_{C-1}$ of predicted distributions that does not depend on the data. Write $\Phi^{(i)}$ for the cells of the partition, $n_i$ for the number of predictions that fall in cell $\Phi^{(i)}$ and $n_A$ for the number that fall in $A$, $\hat r_i$ for the observed distribution of the labels in that cell, and $\hat g_i$ for the mean prediction in it, and let

$$\hat{\mathrm{EM}}_{\varrho} = \sum_{i} \frac{n_i}{n_A}\, \varrho\bigl(\hat r_i, \hat g_i\bigr)$$

be the binned estimate of the [[Expected miscalibration]]. Then, almost surely,

$$\lim_{n \to \infty} \hat{\mathrm{EM}}_{\varrho} \le \mathrm{EM}_{\varrho} .$$ If $\varrho(p, p') = u(p - p')$ for a convex function $u$, equality holds if and only if for every cell $\Phi^{(i)}$ there is a set $\mathcal{E} \subseteq \mathbb{R}^C$ such that $r(g(X)) - g(X) \in \mathcal{E}$ almost surely given $g(X) \in \Phi^{(i)}$, and $u$ coincides almost surely with an affine function on the convex hull of $\mathcal{E}$.

```quote
Theorem 2. Let $𝑑 ∶ Δ_{𝑚−1} × Δ_{𝑚−1} → [0, ∞)$ be a continuous convex function and let $Φ$ be a finite data-independent partition of $𝐴 ⊆ Δ_{𝑚−1}$. Then $lim_{𝑛→∞} \hat{𝜂}_𝑑 ≤ 𝜂_𝑑$, (7) with limit in the almost sure sense. Moreover, if $𝑑$ can be written as $𝑑(𝑝, 𝑝') = 𝑓(𝑝 − 𝑝')$ for a convex function $𝑓$, then equality holds if and only if for every $Φ^{(𝑖)}$ there exists a set $𝑆 ⊆ ℝ^𝑚$ such that $ℙ[𝑟(𝑔(𝑋)) − 𝑔(𝑋) ∈ 𝑆 | 𝑔(𝑋) ∈ Φ^{(𝑖)}] = 1$ and $𝑓$ coincides almost surely with an affine function on the convex hull of $𝑆$.
```

> [!notation]
> - $\hat{\mathrm{EM}}_{\varrho}$ — the binned estimate of the expected miscalibration.
> - $\Phi$ — a finite partition of a set of predicted distributions, fixed independently of the data.
> - $u$ — a convex function such that the distance is $u(p - p')$.
> - $\mathcal{E}$ — a set of vectors in $\mathbb{R}^C$ on which the difference between the calibration function and the prediction concentrates.

## Proof

In the source, Appendix A.2.

## Remarks

- The source writes the expected miscalibration as `η_d` and its binned estimate as `η̂_d`, with `d` the distance; here they are $\mathrm{EM}_{\varrho}$ and $\hat{\mathrm{EM}}_{\varrho}$, because $\eta$ is the learning rate and $d$ the input dimension throughout the wiki.
- The theorem is about a partition held fixed as $n$ grows. With a fixed number of bins and many samples, the source calls the estimator asymptotically inconsistent in many situations, with a negative asymptotic bias, and says that reporting it as the miscalibration of a model can overstate the model's calibration (Section 4.3). [[Expected calibration error]] with equal-width bins is the special case of the total variation distance.
- The theorem is asymptotic in the number of samples; the source leaves the rates of the bias and the variance of binning schemes to future work.
