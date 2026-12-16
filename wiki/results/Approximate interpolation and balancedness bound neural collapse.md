---
type: result
summary: "Approximate interpolation, approximately balanced linear layers and bounded weights and representations bound within-class variability; a well-conditioned linear head also bounds NC2 and NC3."
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2024wide]]"
locator: "Theorem 3.1"
assumes: ["[[One-hot class labels]]", "[[Network ends with at least two linear layers]]", "[[Approximate interpolation of the one-hot labels]]", "[[Approximately balanced linear layers]]", "[[Bounded last hidden representations and linear-layer weights]]", "[[Well-conditioned linear head]]"]
independent-of: [data, initialization, objective, algorithm, regime]
shows: ["[[Neural collapse]]"]
uses: ["[[The four properties of neural collapse]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a network with $L_1$ nonlinear layers and $h\ge2$ linear layers, with $X$ the matrix of training inputs and $Y$ the one-hot label matrix of $C$ classes and $n$ examples, with one column per training example. Let $Z_\ell$ be the output matrix of layer $\ell$, write $s_C(Y)$ for the smallest non-zero singular value of $Y$, and write $\kappa(\cdot)$ for the condition number. Assume

- [[One-hot class labels|one-hot class labels]] and [[Network ends with at least two linear layers|at least two linear layers]];
- [[Approximate interpolation of the one-hot labels|approximate interpolation]] with tolerance $\varepsilon_1>0$, that is, $\lVert Z_L-Y\rVert_{\mathrm{F}}\le \varepsilon_1$;
- [[Approximately balanced linear layers|approximate balancedness]] of the linear layers with tolerance $\varepsilon_2>0$, that is, $\lVert W^{(l+1)\top}W^{(l+1)}-W^{(l)}W^{(l)\top}\rVert\le\varepsilon_2$ for $l=L_1+1,\dots,L-1$;
- [[Bounded last hidden representations and linear-layer weights|bounded representations and weights]] with bound $r>0$, that is, $\lVert Z_{L-2}\rVert,\lVert Z_{L-1}\rVert,\lVert W^{(l)}\rVert\le r$ for $l=L_1+1,\dots,L$.

If $\varepsilon_1\le\min\{s_C(Y),\sqrt{(C-1)n/(4C)}\}$, then

$$\operatorname{NC1}(Z_{L-1})\le \frac{r^2}{n}\frac{\Psi(\varepsilon_1,\varepsilon_2,r)^2}{\bigl(\sqrt{(C-1)/C}-2\varepsilon_1/\sqrt n\bigr)^2},$$

where

$$\Psi(\varepsilon_1,\varepsilon_2,r)=r\left(\frac{\varepsilon_1}{s_C(Y)-\varepsilon_1}+\sqrt{m_{L-1}\varepsilon_2}\right).$$

If in addition the linear part is [[Well-conditioned linear head|well conditioned]] with $\kappa(W^{(L)}\cdots W^{(L_1+1)})\le c_3$, then $\kappa(W^{(L)})$ is bounded as in equation (3) of [[jacot2024wide]], and the class-mean matrix and last weight matrix satisfy the NC2 and NC3 bounds of equations (4) and (5) of that theorem. As $\varepsilon_1,\varepsilon_2\to0$ and the linear part becomes deep and well conditioned, $\Psi\to0$ and $\kappa(W^{(L)})\to1$, so within-class variability vanishes, class means become orthogonal, and the last weight matrix aligns with the class means.

```quote
#### Theorem 3.1 .

If the network satisfies

- •

approximate interpolation, i.e., $\left\|Z_{L}-Y\right\|_{F}\leq\epsilon_{1}$,

- •

approximate balancedness, i.e., $\left\|W_{\ell+1}^{\top}W_{\ell+1}-W_{\ell}W_{\ell}^{\top}\right\|_{op}\leq\epsilon_{2}$, for $\ell\in\{L_{1}+1,\ldots,L-1\}$,

- •

bounded representations and weights, i.e., $\left\|Z_{L-2}\right\|_{op},\left\|Z_{L-1}\right\|_{op},\left\|W_{\ell}\right\|_{op}\leq r$, for $\ell\in\{L_{1}+1,\ldots,L\}$,

then if $\epsilon_{1}\leq\mathop{\rm min}\nolimits\left(s_{K}(Y),\sqrt{\frac{(K-1)N}{4K}}\right)$,

$$\text{NC1}(Z_{L-1})\leq\frac{r^{2}}{N}\frac{(\Psi(\epsilon_{1},\epsilon_{2},r))^{2}}{\left(\sqrt{\frac{K-1}{K}}-\frac{2}{\sqrt{N}}\epsilon_{1}\right)^{2}},$$

(2)

where $\Psi(\epsilon_{1},\epsilon_{2},r)=r\left(\frac{\epsilon_{1}}{s_{K}(Y)-\epsilon_{1}}+\sqrt{n_{L-1}\epsilon_{2}}\right)$.
If we additionally assume that the linear part of the network is not too ill-conditioned, i.e., $\kappa(W_{L:L_{1}+1})\leq c_{3}$, then

$$\kappa(W_{L})\leq c_{3}^{\frac{1}{L_{2}}}(1+\epsilon)^{\frac{1}{L_{2}}}+{c_{3}^{\frac{1}{L_{2}}-1}}\epsilon,$$

(3)

with $\epsilon\hskip-1.00006pt=\hskip-1.00006pt\frac{\frac{L_{2}^{2}}{2}r^{2(L_{2}-1)}\epsilon_{2}}{\frac{(s_{K}(Y)-\epsilon_{1})^{2}}{\left\|X\right\|_{op}^{2}r^{2L_{1}}}-\frac{L_{2}^{2}}{2}r^{2(L_{2}-1)}\epsilon_{2}}$.
Finally,

$\displaystyle\text{NC2}(Z_{L-1})$
$\displaystyle\leq\frac{\kappa(W_{L})+s_{K}(Y)^{-1}r\Psi(\epsilon_{1},\epsilon_{2},r)}{1-s_{K}(Y)^{-1}r\Psi(\epsilon_{1},\epsilon_{2},r)}$

(4)

$\displaystyle\text{NC3}(Z_{L-1},W_{L})$
$\displaystyle\geq\frac{(\sqrt{N}-\epsilon_{1})^{2}+N(\kappa(W_{L}))^{-2}-\left(r\Psi(\epsilon_{1},\epsilon_{2},r)+\sqrt{K}(\kappa(W_{L})^{2}-1)\right)^{2}}{2N\kappa(W_{L})(1+\epsilon_{1})}.$
```

> [!notation]
> - $Z_\ell$ — the output matrix of layer $\ell$.
> - $Y$ — the matrix of one-hot class labels, with one column per training example.
> - $C$ — the number of classes.
> - $L_1$ — the number of nonlinear layers.
> - $h$ — the number of linear layers.
> - $s_C(Y)$ — the smallest non-zero singular value of $Y$.
> - $\kappa$ — the condition number of a matrix, the ratio of its largest to smallest non-zero singular value.
> - $\varepsilon_1$ — the tolerance of approximate interpolation.
> - $\varepsilon_2$ — the tolerance of approximate balancedness.
> - $r$ — the bound on the operator norms of representations and weights.
> - $\Psi$ — the error quantity $r(\varepsilon_1/(s_C(Y)-\varepsilon_1)+\sqrt{m_{L-1}\varepsilon_2})$.
> - $c_3$ — a bound on the condition number of the product of the linear-head matrices.

## Remarks

- The source writes layer indices as $\ell$, weight matrices as `W_\ell`, the number of classes as `K`, and the number of examples as `N`. This note uses the wiki's $W^{(l)}$, $C$ and $n$.
- The theorem is a conditional statement about any parameters satisfying its three conditions. It does not by itself say that gradient descent or a global minimizer reaches those conditions; that is the content of [[Gradient descent with weight decay drives within-class variability to zero]] and [[Every global minimizer of the regularized square loss has bounded linear-head conditioning]].
- NC1 is the ratio of within-class to between-class variability defined in [[The four properties of neural collapse]].
