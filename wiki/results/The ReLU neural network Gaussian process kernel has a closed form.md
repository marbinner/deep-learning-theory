---
type: result
summary: For the ReLU activation, the recursion of the neural network Gaussian process can be integrated in closed form, and the kernel at layer l depends on the previous kernel only through its value and the angle between the two inputs.
rigor: proved
kind: proposition
provenance: published
source: "[[lee2018deep]]"
locator: "Appendix B, Eq. (11)"
uses: ["[[Neural network Gaussian process (definition)]]"]
review: draft
---

Let $\varphi(u) = \max(0, u)$, and let $K^{(1)}, \dots, K^{(L)}$ be the recursion of the [[Neural network Gaussian process (definition)|neural network Gaussian process]]. For $l = 2, \dots, L$, assume $K^{(l-1)}(x, x) > 0$ and $K^{(l-1)}(x', x') > 0$, and define the angle $\psi^{(l-1)}$ by

$$\cos \psi^{(l-1)} = \frac{K^{(l-1)}(x, x')}{\sqrt{K^{(l-1)}(x, x) \, K^{(l-1)}(x', x')}}.$$

Then

$$K^{(l)}(x, x') = \sigma_b^2 + \frac{\sigma_w^2}{2\pi} \sqrt{K^{(l-1)}(x, x) \, K^{(l-1)}(x', x')} \, \Bigl( \sin \psi^{(l-1)} + \bigl(\pi - \psi^{(l-1)}\bigr) \cos \psi^{(l-1)} \Bigr).$$

```quote
In the main text, we noted that the recurrence relation Equation 5 can be computed analytically for certain nonlinearities. In particular, this was computed in Cho & Saul (2009) for polynomial rectified nonlinearities. For ReLU, the result including the weight and bias variance is

$\displaystyle K^{l}(x,x^{\prime})$
$\displaystyle=\sigma^{2}_{b}+\frac{\sigma^{2}_{w}}{2\pi}\sqrt{K^{l-1}(x,x)K^{l-1}(x^{\prime},x^{\prime})}\,\bigg(\sin\theta^{l-1}_{x,x^{\prime}}+(\pi-\theta^{l-1}_{x,x^{\prime}})\cos\theta^{l-1}_{x,x^{\prime}}\bigg),$

$\displaystyle\theta^{l}_{x,x^{\prime}}$
$\displaystyle=\cos^{-1}\bigg(\frac{K^{l}(x,x^{\prime})}{\sqrt{K^{l}(x,x)K^{l}(x^{\prime},x^{\prime})}}\bigg)\,.$

(11)
```

> [!notation]
> - $u$ — the argument of the activation.
> - $\psi^{(l-1)}$ — the angle between the two inputs as measured by the kernel of layer $l-1$, with cosine $K^{(l-1)}(x, x') / \sqrt{K^{(l-1)}(x, x) K^{(l-1)}(x', x')}$.

## Proof

The source states the closed form for the ReLU activation in Appendix B, Equation (11), and gives no proof of it: the main text calls it the well-known arccosine kernel of Cho and Saul (2009), whose form the paper reproduces with the weight and bias variances included (Section 2.3 and Appendix B). The formula is an identity, true and exact, not a heuristic estimate.

## Remarks

The source writes the angle as `\theta`; this wiki uses $\theta$ for the parameters, so the angle is $\psi$ here. The source writes the activation as `\phi`; this wiki writes it $\varphi$.

The right-hand side depends on the two inputs only through the three numbers $K^{(l-1)}(x, x)$, $K^{(l-1)}(x', x')$ and $K^{(l-1)}(x, x')$, which is why the kernel can be computed from a two-dimensional table in the variance and the correlation (Section 2.5 of the source).