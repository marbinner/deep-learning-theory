---
type: result
summary: "The source reports a maximum learning rate above which gradient descent diverges: twice the critical rate for quadratic models and about six times it for ReLU networks."
rigor: empirical
provenance: published
source: "[[zhu2024catapults]]"
locator: "Section 3.1, Remark 1"
assumes: ["[[Squared loss]]", "[[Gradient descent (definition)]]"]
unreported: ["data", "target", "initialization", "regime"]
about: ["[[Catapult phase]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

For full-batch [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]], let $H_0$ be the Hessian of the training objective at initialization, $\theta_0$, and define the critical learning rate at initialization by

$$\eta_{\mathrm{crit}} := \frac{2}{\lambda_{\max}(H_0)} .$$

The source notes that, unless specified otherwise, the critical learning rate is evaluated at initialization. It reports that there is a maximum learning rate $\eta_{\mathrm{max}}$ above which gradient descent diverges, and states that $\eta_{\mathrm{max}} = 2\eta_{\mathrm{crit}}$ for quadratic models and $\eta_{\mathrm{max}} \approx 6\eta_{\mathrm{crit}}$ for ReLU networks.

> [!notation]
> - $\eta_{\mathrm{crit}}$ — the critical learning rate at initialization, two over the largest eigenvalue of the initial Hessian.
> - $\eta_{\mathrm{max}}$ — the maximum learning rate, above which the iterates diverge.

```quote
#### Remark 1 .
We note that the catapult does not occur in all eigendirections, as the learning rate $\eta$ cannot be arbitrarily large. Instead, there is a maximum learning rate ${\eta_{\mathrm{max}}}$ such that if $\eta>{\eta_{\mathrm{max}}}$ the algorithm will diverge.
For instance, ${\eta_{\mathrm{max}}}=2{\eta_{\mathrm{crit}}}$ for quadratic models [85] and ${\eta_{\mathrm{max}}}\approx 6{\eta_{\mathrm{crit}}}$ for ReLU networks [47]. Therefore, for any learning rate $\eta\in({\eta_{\mathrm{crit}}},{\eta_{\mathrm{max}}}$) such that catapult occurs, only the top few eigendirections satisfy $n/\lambda_{i}<{\eta_{\mathrm{max}}}$. We consistently observe that $s$ is a small constant no larger than $10$ in all our experiments.
```

## Method

The source makes this statement in a remark of its theoretical discussion of catapult dynamics, before presenting its network experiments (Section 3.1). Its definition of the critical learning rate is two over the largest Hessian eigenvalue, which it approximates by the largest eigenvalue of the tangent kernel (Section 2 and Section 3.1). The quadratic value is attributed to the neural quadratic model of [[zhu2024quadratic]] and the ReLU value to the experiments of [[lewkowycz2020large]]. In the source's experiments it trains five-layer fully connected and convolutional networks and Wide ResNets 10-10 on CIFAR-10, SVHN and a synthetic dataset, but the remark itself states no separate maximum rate for each architecture.

## Remarks

- The source writes the threshold with the Hessian eigenvalue in its Section 2 and with the tangent kernel elsewhere; for the ReLU networks the value six times the critical rate is the same as the value about twelve over the initial tangent-kernel eigenvalue reported by [[lewkowycz2020large]], since that paper sets its critical rate to two over the initial eigenvalue.
- The statement is not a theorem about finite nonlinear residual networks: it quotes the empirical value for ReLU networks from [[lewkowycz2020large]] and gives no proof of the divergence threshold for a residual architecture.
