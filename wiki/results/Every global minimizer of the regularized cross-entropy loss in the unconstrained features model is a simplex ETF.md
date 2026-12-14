---
type: result
summary: In the unconstrained features model with the cross-entropy loss and weight decay, every global minimizer has all features of a class equal to a positive multiple of its classifier row, and those rows form a simplex ETF.
rigor: proved
kind: theorem
provenance: published
source: "[[zhu2021geometric]]"
locator: "Theorem 3.1"
assumes: ["[[Unconstrained last-layer features]]", "[[Balanced class sizes]]", "[[Feature dimension at least the number of classes]]", "[[Weight decay on the classifier, the features and the bias]]"]
independent-of: [target, initialization, algorithm, regime]
uses: ["[[Simplex equiangular tight frame]]", "[[The four properties of neural collapse]]"]
models: ["[[Unconstrained features model]]"]
review: draft
---

Consider the [[Unconstrained last-layer features|unconstrained last-layer features]] with [[Balanced class sizes|balanced classes]], the cross-entropy loss, and weight decay on the classifier, the features and the bias:

$$f\left(W^{(L)},\{h_{i,c}\},b^{(L)}\right) = \frac{1}{CN}\sum_{c=1}^{C}\sum_{i=1}^{N}\ell_{\mathrm{CE}}\left(W^{(L)} h_{i,c}+b^{(L)}, y_c\right) + \frac{\lambda_W}{2}\lVert W^{(L)}\rVert_{\mathrm{F}}^2 + \frac{\lambda_H}{2}\sum_{c=1}^{C}\sum_{i=1}^{N}\lVert h_{i,c}\rVert^2 + \frac{\lambda_b}{2}\lVert b^{(L)}\rVert^2 .$$

Assume [[Feature dimension at least the number of classes|the feature dimension is at least the number of classes]] and $\lambda_W,\lambda_H,\lambda_b>0$. Then every global minimizer, written $\left(W^{(L)\star}, b^{(L)\star}, \{h^\star_{i,c}\}\right)$, satisfies:

- all rows of $W^{(L)\star}$ have equal norm, and $b^{(L)\star} = b^\star \mathbf{1}_C$ with $b^\star = 0$ whenever the bias is penalized ($\lambda_b > 0$);
- every feature of class $c$ equals one common positive multiple of the classifier row: $h^\star_{i,c} = \sqrt{\lambda_W/(\lambda_H N)}\, w_c^\star$ for every $i$ and $c$;
- for every example $i$, the average over classes of $h^\star_{i,c}$ is zero;
- $W^{(L)\star\top}$, rescaled by the common row norm, is the matrix of a [[Simplex equiangular tight frame|simplex equiangular tight frame]] up to a rotation.

The source's remark says that every global minimizer exhibits the variability collapse and the maximal separation of the simplex ETF — the first two properties of [[The four properties of neural collapse|neural collapse]] in the wiki's listing; it does not say that the third (self-duality) and fourth (nearest class center) follow.

```quote
We begin by characterizing the global solutions of (4), showing that the Simplex ETFs are its only global minimizer. [...]

Assume that the feature dimension $d$ is no smaller than the number of classes $K$, i.e. $d\geq K$, and the number of training samples in each class is balanced, $n=n_{1}=\cdots=n_{K}$. Then any global minimizer $(\bm{W}^{\star},\bm{H}^{\star},\bm{b}^{\star})$ of $f(\mathbf{W},\mathbf{H},\mathbf{b})$ in (4) satisfies [...] where either $b^{\star}=0$ or $\lambda_{\bm{b}}=0$, and the matrix $\bm{W}^{\star\top}\in\mathbb{R}^{d\times K}$ forms a $K$-Simplex ETF (defined in Definition A.1) up to some scaling and rotation, [...]
```

> [!notation]
> - $\ell_{\mathrm{CE}}$ — the cross-entropy loss of a classifier output and a one-hot label.
> - $w_c^\star$ — row $c$ of the optimal classifier $W^{(L)\star}$.

## Proof

The source proves it in Appendix B as Theorem 3.1 by showing directly that every point not of the stated form has strictly larger loss: it derives a lower bound on the cross-entropy term for fixed energy (Lemma B.3) and characterizes when that bound is attained.

## Remarks

The theorem describes global minimizers, not the output of a training run; the companion result on the landscape says that gradient methods reach them. The source writes the feature dimension as `d`, the number of classes as `K`, the per-class sample size as `n`, and the feature matrix as `H`; this page writes $m$, $C$, $N$ and the features $h_{i,c}$. The source's conclusion on the bias is the disjunction: the bias is zero, or the bias is not penalized. Under the assumption above, which penalizes the bias, the bias is zero; if the bias is not penalized, its optimal value need only be constant across classes, not zero.
