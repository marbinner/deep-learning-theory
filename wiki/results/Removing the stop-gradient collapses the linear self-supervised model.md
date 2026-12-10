---
type: result
kind: theorem
summary: In the linear self-supervised model without the stop-gradient, the online weights follow a linear flow with a positive semi-definite matrix and, when its smallest eigenvalue stays positive, decay to zero.
rigor: proved
provenance: published
source: "[[tian2021dynamics]]"
locator: "Theorem 2"
assumes: ["[[Linear self-supervised model with a predictor]]", "[[No stop-gradient]]", "[[Lower bound on the smallest eigenvalue of the update matrix]]", "[[Gradient flow (definition)]]"]
independent-of: ["data", "target", "initialization", "regime"]
shows: ["[[Representational collapse]]"]
about: ["[[Non-contrastive self-supervised learning]]"]
review: draft
---

In the [[Linear self-supervised model with a predictor]], when the target embedding is differentiated like the prediction one ([[No stop-gradient]]) and the target network is a copy of the online network, [[Gradient flow (definition)|gradient flow]] of the squared prediction loss gives

$$\frac{\mathrm{d}}{\mathrm{d}t}\operatorname{vec}(W^{(1)}) = -M(t)\operatorname{vec}(W^{(1)}), \qquad M(t) := \Sigma_{\mathrm{aug}} \otimes (P^\top P + I_m) + \Sigma_{\mathrm{data}} \otimes \tilde{P}^\top \tilde{P} + \lambda I_{md} .$$

The matrix $M(t)$ is positive semi-definite. If its smallest eigenvalue stays above a positive constant, $\inf_{t \ge 0}\lambda_{\min}(M(t)) \ge \lambda_0 > 0$, then $W^{(1)}(t) \to 0$ as $t \to \infty$: the online network forgets every direction of the input and the representation [[Representational collapse|collapses]].

```quote
With $W_{\mathrm{a}}=W$ (SimSiam case), removing the stop-gradient signal yields a gradient update for $W$ given by positive semi-definite (PSD) matrix $H(t):=X^{\prime}\otimes(W_{p}^{\intercal}W_{p}+I_{n_{2}})+X\otimes\tilde{W}_{p}^{\intercal}\tilde{W}_{p}+\eta I_{n_{1}n_{2}}$ (here $\tilde{W}_{p}:=W_{p}-I_{n_{2}}$ and $\otimes$ is the Kronecker product):

$$\frac{\mathrm{d}}{\mathrm{d}t}\mathrm{vec}(W)=-H(t)\mathrm{vec}(W).$$

If the minimal eigenvalue $\lambda_{\min}(H(t))$ over time is bounded below, $\inf_{t\geq 0}\lambda_{\min}(H(t))\geq\lambda_{0}>0$, then $W(t)\rightarrow 0$.
```

> [!notation]
> - $M$ — the update matrix of the dynamics without the stop-gradient: $\frac{\mathrm{d}}{\mathrm{d}t}\operatorname{vec}(W^{(1)}) = -M(t)\operatorname{vec}(W^{(1)})$.
> - $\Sigma_{\mathrm{data}}$ — the covariance of the average augmented view: $\mathbb{E}\left[\bar x(x)\,\bar x(x)^\top\right]$, where $\bar x(x) = \mathbb{E}_{x' \sim p_{\mathrm{aug}}(\cdot \mid x)}[x']$.
> - $\operatorname{vec}$ — the operator that stacks the columns of a matrix into one column.

## Proof

The source proves it in Appendix A. Without the stop-gradient the gradient of the squared distance has two further terms, one through each appearance of $W^{(1)}$ in the target branch, and the sum of all terms is the action of the Kronecker-product matrix $M(t)$ on $\operatorname{vec}(W^{(1)})$. The source then applies its Lemma 2: the derivative of $\frac12\lVert\operatorname{vec}(W^{(1)})\rVert^2$ is $-\operatorname{vec}(W^{(1)})^\top M(t)\operatorname{vec}(W^{(1)})$, which is at most $-\lambda_0\lVert\operatorname{vec}(W^{(1)})\rVert^2$ when the smallest eigenvalue of $M(t)$ is at least $\lambda_0$, so the norm decays at least as fast as $\mathrm{e}^{-\lambda_0 t}$.

## Remarks

- The source writes the update matrix as `H(t)`, the data covariance as `X`, the augmentation covariance as `X^{\prime}`, the online weights as `W` and the weight decay as `\eta`; this wiki writes $M$, $\Sigma_{\mathrm{data}}$, $\Sigma_{\mathrm{aug}}$, $W^{(1)}$ and $\lambda$, because $H$ is the Hessian, $W^{(l)}$ a layer's weight matrix and $\eta$ the learning rate throughout the wiki.
- The theorem's hypothesis is on the update matrix itself, not on the data: the source assumes the bound on $\lambda_{\min}(M(t))$, under which the data, the augmentation and the predictor may be anything that keeps the bound true, and states no condition on the augmentation covariance.
- The theorem is about the gradient without the stop-gradient; the value of the loss is unchanged. The source reads the conclusion as the analytic counterpart of the collapse observed in SimSiam when the stop-gradient is removed (Section 1 and Theorem 2 of the source).
- Nothing in the statement restricts the data distribution, the initialization or the sizes: the decay holds from every starting point, at every width and dimension, and for any data and augmentation for which $M(t)$ has the stated eigenvalue bound.
