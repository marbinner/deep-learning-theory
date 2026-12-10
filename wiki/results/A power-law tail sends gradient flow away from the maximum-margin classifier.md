---
type: result
summary: With a power-law loss on two separable points, gradient flow approaches a direction that is not the maximum-margin one, so the exponential tail is not a convenience.
rigor: heuristic
provenance: published
source: "[[nacson2019convergence]]"
locator: "Appendix H.1"
assumes: ["[[Linearly separable data]]", "[[Linear predictor]]", "[[Loss with a power-law tail]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Maximum-margin classifier]]"]
about: ["[[Max-margin bias on separable data]]"]
review: draft
---

Let the data be the two [[linearly separable data|linearly separable]] points $x_1 = (1, 0)$ and $x_2 = (0, 2)$, both with label $1$, and let the loss satisfy [[loss with a power-law tail]]. Run [[gradient flow (definition)|gradient flow]] on the training loss of a [[linear predictor]],

$$\mathcal{L}(w) = \psi(w^\top x_1) + \psi(w^\top x_2).$$

Then the normalized iterates do not converge to the [[maximum-margin classifier]]: along the flow

$$\frac{w_1(t)}{w_2(t)} \to 2^{1/3}, \qquad \text{while} \qquad \frac{\hat w_1}{\hat w_2} = 2 .$$

```quote
Theorem 2 assumes that $f^{\prime}(t)=\omega\left(t^{-1}\right)$ which implies $f(t)=\omega(\log(t))$, and therefore, if $f(t)=O(\log(t))$, we may not converge to the max margin separator,
i.e. $\lim_{t\rightarrow\infty}{\mathbf{w}}(t)/\|{\mathbf{w}}(t)\|\neq\hat{\mathbf{w}}/\|\hat{\mathbf{w}}\|$. Next, we give an example for such a case.

Consider optimization with a power-law tailed loss

$$\ell\left(u\right)=\begin{cases}u^{-1}&,u>1\\
2-u&,u\leq 1\end{cases},$$

with two data points $\mathbf{x}_{1}=\left(1,0\right)$ and $\mathbf{x}_{2}=\left(0,2\right)$.
In this case $\hat{\mathbf{w}}=\left(1,0.5\right)$ and $\left\|\hat{\mathbf{w}}\right\|=\sqrt{5}/2$.
We take the limit $\eta\rightarrow 0$, and obtain the continuous time
version of GD:

$\displaystyle\dot{w}_{1}\left(t\right)$
$\displaystyle=\frac{1}{w_{1}^{2}\left(t\right)}\,\,;\,\,\dot{w}_{2}\left(t\right)=\frac{0.5}{w_{2}^{2}\left(t\right)}.$

We can analytically integrate these equations to obtain

$\displaystyle\frac{1}{3}w_{1}^{3}\left(t\right)$
$\displaystyle=t+C\,\,;\,\,\frac{1}{3}w_{2}^{3}\left(t\right)=0.5t+C.$

so

$\displaystyle w_{1}\left(t\right)$
$\displaystyle=\sqrt[3]{3t+w_{1}^{3}\left(0\right)}\,\,;\,\,w_{2}\left(t\right)=\sqrt[3]{1.5t+w_{2}^{3}\left(0\right)}.$

therefore, as $t\rightarrow\infty$

$\displaystyle w_{1}\left(t\right)$
$\displaystyle/w_{2}\left(t\right)\rightarrow\sqrt[3]{2}\neq 2=\hat{w}_{1}/\hat{w}_{2}.$
```

## Derivation

The source takes the learning rate to zero, so that gradient descent becomes gradient flow, and integrates the flow exactly. With the power-law loss the two coordinates decouple:

$$\dot w_1 = \frac{1}{w_1^2}, \qquad \dot w_2 = \frac{1}{2 w_2^2}.$$

Integrating gives $w_1(t)^3 = 3t + w_1(0)^3$ and $w_2(t)^3 = 1.5t + w_2(0)^3$, so the ratio of the coordinates tends to $(3/1.5)^{1/3} = 2^{1/3}$. The maximum-margin classifier of the two points is $\hat w = (1, 1/2)$, whose ratio is $2$. The limits differ, so the direction is not the maximum-margin one.

## Remarks

- The source writes the loss as `\ell(u)` and the iterates as `w(t)`; this page uses $\psi$ and $w_t$.
- The computation is a derivation for gradient flow, not a theorem about gradient descent at a fixed learning rate. The source presents it as an example of the failure of its general-tail theorem when the tail is polynomial.
- The initialization does not affect the limiting ratio: the constants $w_1(0)^3$ and $w_2(0)^3$ vanish against $t$.
