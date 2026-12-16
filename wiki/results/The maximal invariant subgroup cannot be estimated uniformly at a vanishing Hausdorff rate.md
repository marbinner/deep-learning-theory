---
type: result
summary: "There are arbitrarily close Hölder regression functions with different maximal symmetries, so no estimator of the maximal subgroup achieves a vanishing uniform Hausdorff error even with growing samples."
rigor: proved
provenance: published
source: "[[christie2024symmetry]]"
locator: "Example 6.1"
assumes: ["[[Nonparametric regression with iid design on a compact space]]", "[[Holder smooth regression function]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Learning unknown symmetries]]"]
review: draft
---

Consider regression on the closed unit ball in $\mathbb{R}^3$ with uniform covariate measure and standard Gaussian noise of variance one around the target. Let
$$f_3(x)=\exp(-(x_1^2+x_2^2)),\qquad f_2(x)=\exp(-(x_1^2+x_3^2)).$$
Both lie in the Hölder class $\mathcal{F}(M,2)$ for some $M$. Their maximal invariant subgroups in the three-dimensional rotation group $SO(3)$ are different rotation subgroups around the third and second coordinate axes (`S^1_z` and `S^1_y` in the source); the functions are also invariant under reflections through the planes spanned by the first two coordinate axes and by the first and third coordinate axes, which lie outside $SO(3)$ and give their maximal symmetries in the full orthogonal group `O(3)`. For any $c\in(0,1]$, the scaled targets $cf_3$ and $cf_2$ give two probability laws $P_0$ and $P_1$ whose Kullback–Leibler divergence is $\frac{c^2}{2}\lVert f_3-f_2\rVert_{L_2}^2$. Taking $c=\sqrt{n^{-1}\lVert f_3-f_2\rVert_{L_2}^{-2}\log 4}$ makes the divergence at most $n^{-1}\log 2$, so Le Cam's lemma yields a positive constant lower bound:
$$\inf_{\hat G}\sup_{f^\star\in\mathcal{F}(M,2)}\mathbb{E}_{f^\star}\bigl[\Delta\bigl(\hat G,G_{\max}(f^\star)\bigr)\bigr]\ge \frac{\Delta\bigl(G_{\max}(f_3),G_{\max}(f_2)\bigr)}{16}.$$
Thus the exact maximal symmetry cannot be estimated uniformly at a rate that vanishes with $n$ over the Hölder class.

```quote
#### Example 6.1 .

Suppose that $\mathcal{X}=\overline{B_{\mathbb{R}^{3}}(0,1)}$ and $\mu=U(\mathcal{X})$. Consider the functions $f_{3}(x)=\exp(-(x_{1}^{2}+x^{2}_{2}))$ and $f_{2}=\exp(-(x_{1}^{2}+x^{3}_{2}))$, which are invariant to rotations around the $z$-axis ($S^{1}_{z}$) and $y$-axis ($S^{1}_{y}$) respectively, as well as reflections through the $x$-$y$ plane ($R_{1}$) and $x$-$z$ plane ($R_{2}$) respectively, giving their maximal symmetries. Both are in the Hölder class $\mathcal{F}(L,2)$ for some $L$. This is also true for any multiple of these functions by $c\in(0,1]$.

Suppose we have normally distributed noise of standard deviation 1, so $Y_{i}\mid X_{i}\sim N(f(X_{i}),1)$. Consider that we can create hypotheses $P_{0}:f=cf_{3}$ and $P_{1}:f=cf_{2}$ with $KL(P_{0},P_{1})$ arbitrarily small Kullback-Leibler divergence.

[...]

using the fact that $KL(N(\mu_{1},1),N(\mu_{2},1))=(\mu_{1}-\mu_{2})^{2}/2$ and writing $\phi$ for the density of a standard normal. So taking $c=\sqrt{n^{-1}\|f_{x}-f_{y}\|_{2}^{-2}\log(4)}$ ensures $KL(P_{0},P_{1})\leq n^{-1}\log 2$, and thus Le Cam’s lemma (Tsybakov,, 2008) implies

$\displaystyle\inf_{\hat{G}}\sup_{f\in\mathcal{F}(L,2)}\mathbb{E}_{f}\big(d_{\mathrm{Haus}(SO(3))}(\hat{G},G_{\max}(f))\big)\geq\frac{d_{\mathrm{Haus}(SO(3))}(G_{\max}(f_{0},SO(3)),G_{\max}(f_{1},SO(3)))}{16}$

(6.5)

Since this bound is a positive constant, we see this problem is essentially intractable.
```

> [!notation]
> - $f_3$, $f_2$ — the two target functions whose maximal symmetries differ.
> - $M$ — the Hölder radius; the source writes it `L`.
> - $c$ — the scalar multiplying the target functions.
> - $P_0$, $P_1$ — the two regression laws for the scaled targets.
> - $\hat G$ — an estimator of the maximal subgroup.
> - $G_{\max}$ — the maximal invariant subgroup of the three-dimensional rotation group $SO(3)$ for a target; $G_{\max}(f^\star)$ is its value at $f^\star$.
> - $\Delta$ — the Hausdorff distance between subgroups.

## Proof

The proof is Example 6.1 of the source. The two target functions are arbitrarily close in $L_2$ and in Kullback–Leibler divergence when scaled by a small $c$, while their maximal invariant subgroups of the three-dimensional rotation group are distinct closed one-dimensional subgroups, so the Hausdorff distance between them is a positive constant. Le Cam's two-point lemma (Tsybakov, 2008) then gives the lower bound on the minimax expected Hausdorff error in Eq. (6.5) of the source. The source points out that despite this negative result for exact group recovery, a subgroup estimate that is not exactly maximal can still be useful for estimating the regression function with sufficiently small asymptotic bias (Section 6.3).
