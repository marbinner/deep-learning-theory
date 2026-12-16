---
type: result
summary: In two-task linear regression with a random rotated subspace, the worst-case expected forgetting is given, up to order 1/d, by a cubic polynomial in the overparameterization proxy with coefficients set by the rotated dimension fraction.
rigor: proved
kind: theorem
provenance: published
source: "[[goldfarb2024joint]]"
locator: "Theorem 3, Section 2.3"
assumes: ["[[Two tasks differ by a random orthogonal rotation in an m-dimensional subspace]]", "[[The first task is realizable by a linear model]]", "[[Two linear regression tasks with squared loss are fitted sequentially by least squares from zero]]", "[[Squared loss on each of two linear regression tasks]]"]
models: ["[[Linear regression]]"]
about: ["[[Memory needed for continual learning]]"]
shows: ["[[Catastrophic forgetting]]"]
review: draft
---

Take two linear-regression tasks with $n$ examples in $\mathbb{R}^d$ and shared labels $y$, with $d\ge 4$, rank $1\le r\le d$, rotated-subspace dimension $2\le \rho\le d$, and $n\ge r$. The first task has an arbitrary realizable data matrix $X_1$ of rank $r$, and the second has data matrix $X_2=X_1Z$, where $Z$ rotates a uniformly random $\rho$-dimensional subspace and fixes its orthogonal complement ([[Two tasks differ by a random orthogonal rotation in an m-dimensional subspace]]). Starting from zero, each task is fitted sequentially to its least-squares solution ([[Two linear regression tasks with squared loss are fitted sequentially by least squares from zero]]). Write $\alpha=\rho/d$ for the rotated-subspace fraction and $\beta=1-r/d$ for the overparameterization proxy. Then the maximum over full-rank-$r$ data matrices $X_1$ of the normalized expected forgetting of task 1 after task 2 is

$$\alpha\Bigl(2+\beta(\alpha^3-6\alpha^2+11\alpha-8)+\beta^2(-5\alpha^3+22\alpha^2-30\alpha+12)+\beta^3(5\alpha^3-18\alpha^2+20\alpha-6)\Bigr)+O\!\left(\frac{1}{d}\right),$$

where the normalization divides by $\lVert X_1\rVert^2\lVert X_1^+X_1w^\star\rVert^2$ and expectations are over $Z$ ([[The first task is realizable by a linear model]]). In the highly overparameterized limit $\beta\to1$ this becomes $\alpha^2(1-\alpha)^2$, largest at $\alpha=1/2$; at the interpolation threshold $\beta=0$ it becomes $2\alpha$, increasing with $\alpha$ (decreasing with similarity).

```quote
#### Theorem 3 .

Let ${p\geq 4},d\in\left\{1,\dots,p\right\},m\geq 2$.
Define $\mathcal{X}_{p,d}\triangleq\left\{\,\mathbf{X}\in\mathbb{R}^{n\times p}\mid n\geq\operatorname{rank}(\mathbf{X})=d\,\right\}$.
Define
the Dimensionality of Transformed Subspace
$\alpha\triangleq\frac{m}{p}$ as our proxy for task dissimilarity
and $\beta\triangleq 1-\frac{d}{p}$ as our proxy for overparameterization.
Then, for any solution ${\mathbf{w}^{\star}\in\mathbb{R}^{p}}$ (Assumption 1),
the (normalized) worst-case expected forgetting per Def. 2
(obtained by Scheme 1) is

$\displaystyle\max_{\begin{subarray}{c}\mathbf{X}\in\mathcal{X}_{p,d}\end{subarray}}\!\frac{\mathbb{E}_{\mathbf{O}}F(\mathbf{O};\mathbf{X},\mathbf{w}^{\star})}{\|{\mathbf{X}}\|^{2}_{2}\|{\mathbf{X}^{+}\mathbf{X}\mathbf{w}^{\star}}\|^{2}}\!=\!\alpha\bigg(\!2+\beta\left(\alpha^{3}-6\alpha^{2}+11\alpha-8\right)+\beta^{2}\left(-5\alpha^{3}+22\alpha^{2}-30\alpha+12\right)+$

$\displaystyle\hskip 129.46011pt\beta^{3}\left(5\alpha^{3}-18\alpha^{2}+20\alpha-6\right)\!\bigg)+\mathcal{O}\left(\frac{1}{p}\right),$
```

> [!notation]
> - $r$ — the rank of the first task's data matrix; the source writes it `d`.
> - $\rho$ — the dimension of the randomly rotated subspace; the source writes it `m`.
> - $\alpha$ — the rotated-subspace fraction $\rho/d$; the source's proxy for task dissimilarity.
> - $\beta$ — the overparameterization proxy $1-r/d$.
> - $X_1$ — the first task's $n\times d$ data matrix; $X_1^+$ is its pseudoinverse.
> - $Z$ — the Haar-random orthogonal transformation applied to the rotated subspace; the source writes it `\mathbf{O}`.
> - $w^\star$ — a weight vector realizing the first task.
> - $F$ — the forgetting: task 1 squared loss after learning task 2.

## Proof

The proof is in Appendix C of the source. It writes the forgetting after the two least-squares projections as a norm of $X_1(X_1Z)^+X_1(I-Z)X_1^+X_1w^\star$, bounds it by to saturate when all nonzero singular values of $X_1$ are equal, and computes the expectation over the Haar-random orthogonal transformations from exact moments of entries of orthogonal matrices (Lemmas 6 and 8). The leading terms give the displayed polynomial and the remainder is $O(1/d)$.

## Remarks

- The result is for two tasks and is a worst-case training loss over $Z$; it has no replay, no stored-example budget, and does not bound generalization or the error on a longer sequence ([[goldfarb2024joint]], Section 4.1).
- The source shows that high task similarity reduces forgetting most clearly at high overparameterization, while at intermediate similarity the forgetting is largest when the model is highly overparameterized and decreases monotonically near the interpolation threshold (Sections 2.3.1–2.3.2).
- Its neural experiments use partially permuted MNIST and EMNIST with two-layer MLPs and report a cap-shaped dependence of forgetting on permutation size at width 400, weaker at width 20 or 40 (Section 3).
