---
type: result
summary: "At any global minimizer of the regularized squared loss, if the nonlinear layers can fit the labels with bounded parameter norm and the penalty is small, the linear head has bounded conditioning and NC1, NC2 and NC3 hold."
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2024wide]]"
locator: "Theorem 5.2"
assumes: ["[[One-hot class labels]]", "[[Network ends with at least two linear layers]]", "[[Activation with derivative between gamma and one]]", "[[Nonlinear layers represent the labels at the training inputs]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Exact minimizer of the training objective]]"]
independent-of: [initialization, regime]
shows: ["[[Neural collapse]]"]
uses: ["[[The four properties of neural collapse]]", "[[Approximate interpolation and balancedness bound neural collapse]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the network have $L_1$ nonlinear layers followed by $h\ge2$ linear layers, activation $\varphi$ satisfying [[Activation with derivative between gamma and one|the derivative bounds]], input matrix $X$, one-hot label matrix $Y$ with rows in the canonical basis, and parameters $\theta$. Assume [[Nonlinear layers represent the labels at the training inputs|there are parameters $\theta_{\mathrm{nl}}$ of the nonlinear layers with $Z_{L_1}(\theta_{\mathrm{nl}})=Y$ and $\lVert\theta_{\mathrm{nl}}\rVert^2=c$]].

For any $0<\varepsilon_1<s_C(Y)$, consider any global minimizer ([[Exact minimizer of the training objective|exact minimizer]]) of

$$\mathcal{L}_\lambda(\theta)=\frac12\lVert Y-Z_L(\theta)\rVert_{\mathrm{F}}^2+\frac{\lambda}{2}\lVert\theta\rVert^2$$

with $\lambda\le\varepsilon_1^2/(C(L_1+h)+c)$. At that minimizer,

$$\kappa(W_{L:L_1+1})\le\left(\frac{\lVert X\rVert}{s_C(Y)-\varepsilon_1}\right)^C\exp\left(\frac12\bigl(c-L_1C+L_1C\log C\bigr)\right),$$

$$\kappa(W^{(L)})\le\left(\frac{\lVert X\rVert}{s_C(Y)-\varepsilon_1}\right)^{C/L_1}\exp\left(\frac{1}{2L_1}\bigl(c-L_1C+L_1C\log C\bigr)\right).$$

Consequently the NC1, NC2 and NC3 bounds of [[Approximate interpolation and balancedness bound neural collapse|Theorem 3.1]] hold with $\kappa(W^{(L)})$ bounded as above and $\varepsilon_2=0$.

```quote
#### Theorem 5.2 .

Let $\sigma$ satisfy Assumption 4.2. Assume there exist parameters of the nonlinear part $\theta_{nonlin}=(W_{\ell})_{\ell=1}^{L_{1}}$ such that $Z_{L_{1}}=Y$ and $\|\theta_{nonlin}\|_{2}^{2}=c$. Then, at any global minimizer of the regularized loss $\mathcal{L}_{\lambda}(\theta)=\frac{1}{2}\left\|Y-Z_{L}\right\|_{F}^{2}+\frac{\lambda}{2}\left\|\theta\right\|_{2}^{2}$
with $\lambda\leq\frac{\epsilon_{1}^{2}}{KL+c}$, we have

$$\begin{split}\kappa(W_{L:L_{1}+1})&\leq\left(\frac{\left\|X\right\|_{op}}{s_{K}(Y)-\epsilon_{1}}\right)^{K}\exp\left(\frac{1}{2}\left(c-L_{1}K+L_{1}K\log K\right)\right),\\
\kappa(W_{L})&\leq\left(\frac{\left\|X\right\|_{op}}{s_{K}(Y)-\epsilon_{1}}\right)^{\frac{K}{L_{1}}}\exp\left(\frac{1}{2L_{1}}\left(c-L_{1}K+L_{1}K\log K\right)\right).\end{split}$$

(18)

This implies that the bounds on NC1, NC2 and NC3 in (2), (4) and (5), respectively, hold with $\kappa(W_{L})$ upper bounded as above and $\epsilon_{2}=0$.
```

> [!notation]
> - $Z_l$ — the output matrix of layer $l$.
> - $Y$ — the matrix of one-hot class labels.
> - $C$ — the number of classes.
> - $\theta_{\mathrm{nl}}$ — the parameters of the nonlinear layers.
> - $c$ — the squared norm of $\theta_{\mathrm{nl}}$.
> - $L_1$ — the number of nonlinear layers.
> - $h$ — the number of linear layers.
> - $\kappa$ — the condition number of a matrix.
> - $s_C(Y)$ — the smallest non-zero singular value of $Y$.
> - $\varepsilon_1$ — the tolerance in the conditioning bound.

## Remarks

- The source writes the number of classes as `K`, the total number of layers as `L := L_1 + L_2` in Theorem 5.2 (where `L_2` is its number of linear layers), the linear-head product as `W_{L:L_1+1}`, and the last weight matrix as `W_L`; this note writes $C$, $L_1+h$ for the total number of layers, $W_{L:L_1+1}$ and $W^{(L)}$. Its proof sketch bounds the total parameter norm by `K L_2 + c` (and the regularized cost by `\frac{\lambda}{2}(K L_2 + c)`); Theorem 5.2 itself states the threshold as `K L + c`.
- The source leaves the requirement $\varepsilon_1<s_C(Y)$ implicit in the denominator; this note states it explicitly. Without it, $s_C(Y)-\varepsilon_1$ is not a positive lower bound and the right-hand side is not defined.
- The source notes that the existence of nonlinear parameters fitting the labels is guaranteed for large enough width by approximation results or convergence results.
