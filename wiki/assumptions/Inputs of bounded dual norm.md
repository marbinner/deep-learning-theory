---
type: assumption
summary: "The inputs have finite dual norm: their largest dual norm is a finite bound, so the margin problem of the mirror geometry is bounded away from zero."
axis: data
source: "[[yang2026implicit]]"
locator: "Assumption 4"
review: draft
---

The training inputs have finite dual norm in the mirror geometry: with the dual norm $\lVert \cdot \rVert_{\psi,\star}$ of the smoothed mirror potential of [[Absolutely homogeneous smoothed mirror potential]],

$$C_X := \max_i \lVert x_i \rVert_{\psi,\star} < \infty .$$

```quote
Finally, we assume that the
dataset is linearly separable and that the data vectors are bounded
(Ji and Telgarsky 2018; Zhang et al. 2024; Fan et al. 2025).

#### Assumption 3 .

There exists $w^{*}\in\mathbb{R}^{d}$ such that
$\left\langle a_{i},w^{*}\right\rangle>0$ for every $i\in[n]$.

#### Assumption 4 .

$C_{X}:=\max_{i\in[n]}\left\lVert x_{i}\right\rVert_{\psi,*}<\infty$.
```

> [!notation]
> - $C_X$ — the largest dual norm of the training inputs in the mirror geometry.
> - $u$ — the maximum-margin direction of the mirror geometry: the direction in the unit ball of the mirror norm with the largest smallest training margin.
> - $\gamma_\psi$ — the maximum margin of the mirror geometry: the smallest training margin that a separator of mirror norm at most one achieves.

## Remarks

- For a linear predictor the inputs are only ever used through their inner products with the weights, so this is a scaling condition on the data relative to the norm the geometry measures, not a constraint on the classifier. The positivity of the maximum margin $\gamma_\psi$ comes from [[linearly separable data]] alone, as the definition of [[Maximum-margin direction of the mirror geometry]] states it; what the bound $C_X$ does is give the normalized gradient a guaranteed alignment with the maximum-margin direction $u$: its inner product with $u$ is at most $-\gamma_\psi / C_X$ (the source's Lemma B.1), and it turns a bound on the directional error into a bound on the margin gap. Both symbols are as [[Maximum-margin direction of the mirror geometry]] declares them.
- The assumption is a finite bound on finitely many vectors and holds for every finite data set; the source states it as a standing condition.
- [[Inputs in a ball of bounded norm]] bounds the Euclidean norms instead; for a mirror norm the two conditions are related through the norm equivalence in finite dimensions, but the constants differ.