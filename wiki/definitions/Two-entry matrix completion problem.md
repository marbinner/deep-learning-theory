---
type: definition
kind: object
summary: The 2-by-2 matrix completion problem with the three observations b_12 = 1, b_21 = 1, b_22 = 0, on which norms and rank pull in opposite directions.
axis: target
source: "[[razin2020implicit]]"
locator: "Equation (6)"
models: ["[[Matrix factorization]]"]
review: draft
---

The **two-entry matrix completion problem** completes a $2$-by-$2$ matrix $W$ from the observations

$$\Omega = \{(1,2), (2,1), (2,2)\}, \qquad b_{1,2} = 1, \quad b_{2,1} = 1, \quad b_{2,2} = 0 ,$$

by minimizing the squared loss $\ell(W) = \frac{1}{2} \sum_{(i,j) \in \Omega} (W_{ij} - b_{ij})^2$. Its solution set — the matrices with zero loss — is

$$\mathcal{S} = \left\{ W \in \mathbb{R}^{2,2} : W_{1,2} = 1, \, W_{2,1} = 1, \, W_{2,2} = 0 \right\} ,$$

and its single unobserved entry $W_{1,1}$ is free. Proposition 1 of [[razin2020implicit]] shows that on $\mathcal{S}$ every norm and quasi-norm is minimized by confining $W_{1,1}$ to a bounded interval, while the [[effective rank of a matrix (definition)|effective rank]] and the distance from the infimal rank are minimized by letting $|W_{1,1}|$ grow: the two objectives contradict each other on this solution set.

```quote
Consider the problem of completing a $2$-by-$2$ matrix based on the following observations: [...] The solution set for this problem (i.e. the set of matrices obtaining zero loss) is: [...] Proposition 1 below states that minimizing a norm or quasi-norm along $W\in{\mathcal{S}}$ requires confining $(W)_{1,1}$ to a bounded interval, which for Schatten-$p$ (quasi-)norms (in particular for nuclear, Frobenius and spectral norms)
```

> [!notation]
> - $\mathcal{S}$ — the solution set of the completion problem: the matrices that attain zero loss.
> - $\mathrm{irank}(\mathcal{S})$ — the infimal rank of $\mathcal{S}$: the smallest rank such that the distance from $\mathcal{S}$ to the matrices of that rank is zero.

## Remarks

- The problem is chosen, not typical: its solution set is exactly what makes norm minimization and rank minimization pull apart. [[razin2020implicit]] extend it to larger dimensions and perturbed observations in their Appendix C.
- The source writes the observations as `b_{1,2}`, `b_{2,1}`, `b_{2,2}` and the solution set as `\mathcal{S}`, as here.
