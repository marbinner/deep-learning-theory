---
type: result
summary: Gradient descent with small weight decay and learning rate on the regularized squared loss drives within-class variability to zero in wide pyramidal networks with a smooth activation and at least two linear layers.
rigor: proved
kind: theorem
provenance: published
source: "[[jacot2024wide]]"
locator: "Theorem 4.4"
assumes: ["[[One-hot class labels]]", "[[Network ends with at least two linear layers]]", "[[Pyramidal network with a wide first layer]]", "[[Activation with derivative between gamma and one]]", "[[Initialization satisfying the singular-value lower bound]]", "[[Bounded training inputs]]", "[[Squared loss]]", "[[L2 regularization (definition)]]", "[[Gradient descent (definition)]]"]
independent-of: [regime]
shows: ["[[Neural collapse]]"]
uses: ["[[The four properties of neural collapse]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a network with $L_1$ nonlinear layers and $h\ge2$ linear layers, activation $\varphi$, parameters $\theta$, $C$ classes and $n$ training examples. Assume [[One-hot class labels|one-hot class labels]], [[Network ends with at least two linear layers|at least two linear layers]], the [[Pyramidal network with a wide first layer|pyramidal topology]], an activation satisfying [[Activation with derivative between gamma and one|the derivative bounds]], an initialization satisfying [[Initialization satisfying the singular-value lower bound|the singular-value lower bound]], and [[Bounded training inputs|inputs bounded by $\rho\ge1$]].

Train the network by [[Gradient descent (definition)|gradient descent]] on the $\lambda$-regularized [[Squared loss|squared loss]] with [[L2 regularization (definition)|L2 regularization]],

$$\mathcal{L}_\lambda(\theta)=\frac12\lVert Z_L(\theta)-Y\rVert_{\mathrm{F}}^2+\frac{\lambda}{2}\lVert\theta\rVert^2,$$

for $k$ steps with step size $\eta$, and let $Z_\ell^t$ be the output of layer $\ell$ after $t$ steps. Fix tolerances $0<\varepsilon_1\le\frac12\sqrt{(C-1)n/C}$ and $\varepsilon_2>0$. If $\lambda>0$, $\eta>0$ and $k$ satisfy the bounds of equation (10) of Theorem 4.4—in particular small enough weight decay and learning rate and enough steps—then

$$\operatorname{NC1}(Z_{L-1}^{k})\le\frac{r^2}{n}\frac{\Psi(\varepsilon_1\sqrt2,\varepsilon_2,r)}{\bigl(\sqrt{(C-1)/C}-2\sqrt2\,\varepsilon_1/\sqrt n\bigr)^2},$$

where

$$\Psi(\varepsilon_1,\varepsilon_2,r)=r\left(\frac{\varepsilon_1}{s_C(Y)-\varepsilon_1}+\sqrt{m_{L-1}\varepsilon_2}\right)$$

and

$$r=\max\left\{\varepsilon_1\sqrt{\frac2\lambda},\ \left(\varepsilon_1\sqrt{\frac2\lambda}\right)^{L-2}\lVert X\rVert,\ \left(\varepsilon_1\sqrt{\frac2\lambda}\right)^{L-1}\lVert X\rVert\right\}.$$

In particular, taking $\lambda$ of order $\varepsilon_1^2$ and $\eta$ of order $\varepsilon_2$ gives $r$ of constant order, and the within-class variability vanishes as $\varepsilon_1,\varepsilon_2\to0$.

```quote
#### Theorem 4.4 .

Let the network satisfy Assumption 4.1,
$\sigma$ satisfy Assumption 4.2
and the initial conditions satisfy Assumption 4.3.
Fix $0<\epsilon_{1}\leq\frac{1}{2}\sqrt{\frac{(K-1)N}{K}}$, $\epsilon_{2}>0$, let $b\geq 1$ be s.t. $\|X_{:i}\|_{2}\leq b$ for all $i$, and run $k$ steps of $\lambda$-regularized GD with step size $\eta$, where

$$\begin{split}\lambda&\leq\mathop{\rm min}\nolimits\left(2\left(\frac{\gamma}{2}\right)^{L-2}\lambda_{F}\lambda_{3\to L},\frac{2C_{0}(\theta_{0})}{\left\lVert\theta_{0}\right\rVert_{2}^{2}},\frac{\epsilon_{1}^{2}}{18(\left\lVert\theta_{0}\right\rVert_{2}+\lambda_{F}/2)^{2}}\right),\\
\eta&\leq\mathop{\rm min}\nolimits\left(\frac{1}{2\beta_{1}},\frac{1}{5N\beta b^{3}\mathop{\rm max}\nolimits\left(1,\left(\frac{2\epsilon_{1}^{2}}{\lambda}\right)^{3L/2}\right)L^{5/2}},\frac{1}{2\lambda},\left(\frac{\lambda}{2\epsilon_{1}^{2}}\right)^{L_{1}+L}\frac{\epsilon_{2}}{4\|X\|_{op}^{2}}\right),\\
k&\geq\left\lceil\frac{\log\frac{\lambda m_{\lambda}}{C_{\lambda}(\theta_{0})-\lambda m_{\lambda}}}{\log(1-\eta\frac{\alpha}{8})}\right\rceil+\left\lceil\frac{\log\frac{\lambda\epsilon_{2}}{4\epsilon_{1}^{2}}}{\log(1-\eta\lambda)}\right\rceil,\end{split}$$

(10)

with $\beta_{1}=5N\beta b^{3}\left(\prod_{\ell=1}^{L}\mathop{\rm max}\nolimits(1,\bar{\lambda}_{\ell})\right)^{3}L^{5/2}$, $m_{\lambda}=(1+\sqrt{4\lambda/\alpha})^{2}\left(\left\|\theta_{0}\right\|_{2}+r_{0}\right)^{2}$, $r_{0}=\frac{1}{2}\mathop{\rm min}\nolimits(\lambda_{F},\mathop{\rm min}\nolimits_{\ell\in\{3,\ldots,L\}}\lambda_{\ell})$, and $\alpha=2^{-(L-3)}\gamma^{L-2}\lambda_{F}\lambda_{3\to L}$.
Then, we have that

$$\text{NC1}(Z_{L-1}^{k})\leq\frac{r^{2}}{N}\frac{\Psi(\epsilon_{1}\sqrt{2},\epsilon_{2},r)}{\left(\sqrt{\frac{K-1}{K}}-\frac{2\sqrt{2}}{\sqrt{N}}\epsilon_{1}\right)^{2}},$$

(11)

with $\Psi(\epsilon_{1},\epsilon_{2},r)=r\left(\frac{\epsilon_{1}}{s_{K}(Y)-\epsilon_{1}}+\sqrt{n_{L-1}\epsilon_{2}}\right)$ and

$$r=\mathop{\rm max}\nolimits\left(\epsilon_{1}\sqrt{\frac{2}{\lambda}},\left(\epsilon_{1}\sqrt{\frac{2}{\lambda}}\right)^{L-2}\|X\|_{op},\left(\epsilon_{1}\sqrt{\frac{2}{\lambda}}\right)^{L-1}\|X\|_{op}\right).$$

(12)

In words, if regularization and learning rate are small enough and we run GD for sufficiently long (as in (10)), then the within-class variability vanishes (as in (11)).
```

> [!notation]
> - $Z_\ell^t$ — the output matrix of layer $\ell$ after $t$ gradient-descent steps.
> - $Y$ — the matrix of one-hot class labels.
> - $C$ — the number of classes.
> - $L_1$ — the number of nonlinear layers.
> - $h$ — the number of linear layers.
> - $s_C(Y)$ — the smallest non-zero singular value of $Y$.
> - $\varepsilon_1$ — the target interpolation tolerance in the bound.
> - $\varepsilon_2$ — the target balancedness tolerance in the bound.
> - $r$ — the bound on the linear-head weights and representations, given in the statement.
> - $\Psi$ — the error term $r(\varepsilon_1/(s_C(Y)-\varepsilon_1)+\sqrt{m_{L-1}\varepsilon_2})$.

## Remarks

- The source writes the output of layer $\ell$ after $k$ steps as `Z_\ell^k`, the number of classes as `K`, and the number of examples as `N`; this note uses $Z_\ell^t$, $C$ and $n$.
- Equation (11) of the source writes $\Psi$ to the first power, whereas its Theorem 3.1 has $\Psi^2$; the statement above reproduces the source's equation (11). The conclusion that the bound tends to zero as the tolerances vanish is the source's own interpretation.
- The theorem proves only NC1. NC2 and NC3 are not proved along this gradient descent trajectory without an additional conditioning assumption or a different argument; see [[Every global minimizer of the regularized square loss has bounded linear-head conditioning]].
