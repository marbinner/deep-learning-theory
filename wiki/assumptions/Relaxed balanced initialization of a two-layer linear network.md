---
type: assumption
summary: At initialization the difference of the two hidden Gram matrices of a two-layer linear network is a multiple of the identity, where exact balance asks that it be zero.
axis: initialization
source: "[[marcotte2026intrinsic]]"
locator: "Definition 3.6"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

A [[deep linear network (definition)|linear network]] with $L = 2$ and width $m$ is **relaxed balanced** at initialization if there is a real number $\nu$ with

$$W^{(2)\top} W^{(2)} - W^{(1)} W^{(1)\top} = \nu I_m \qquad \text{at } t = 0 .$$

```quote
We say that $\theta_{L}\coloneqq(U_{L},\cdots,U_{1})$ satisfies the relaxed balanced condition if there exists $\bm{\lambda}\coloneqq(\lambda_{i})_{i}\in\mathbb{R}^{L-1}$ such that

$$U_{i+1}^{\top}U_{i+1}-U_{i}U_{i}^{\top}={\lambda_{i}}\mathrm{Id},\quad\forall 1\leq i\leq L-1.$$ (12)
```

> [!notation]
> - $\nu$ — the imbalance of the two layers: the number that the difference of the hidden Gram matrices is a multiple of.

## Remarks

- The difference is conserved by gradient flow, so the condition holds at every time if it holds at the start. The case $\nu = 0$ is balance, the two-layer case of [[Balanced initialization of a deep matrix factorization]].
- For $\nu > 0$ the matrix $W^{(2)}$ has rank $m$, which needs $m \le c$. For $\nu < 0$ the matrix $W^{(1)}$ has rank $m$, which needs $m \le d$.
- [[Isotropic imbalance initialization at a vanishing scale]] meets the condition with one factor equal to zero. Such a start is relaxed balanced and does not have two factors of full rank.
- The source states the condition for any depth, with one number for each pair of neighbouring layers. It says that Dominé et al. used the same condition under the name of balance with a parameter.
