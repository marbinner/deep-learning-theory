---
type: result
summary: If the scalar prediction is twice differentiable in the parameters, the average of the predictions of nearby networks differs from the prediction of their averaged weights by second order in the spread of the weights.
rigor: proved
kind: proposition
provenance: published
source: "[[izmailov2018averaging]]"
locator: "Section 3.5"
assumes: ["[[Predictions twice differentiable in the parameters]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
about: ["[[Weight averaging]]"]
review: draft
---

Fix an input $x$, and let $f(x; \theta)$ be the scalar prediction of the network with parameters $\theta$. Let $\theta_1, \dots, \theta_n$ be parameter vectors, $\bar\theta = \frac{1}{n}\sum_{i=1}^{n}\theta_i$ their average, and $\Delta_i = \theta_i - \bar\theta$, so that $\sum_{i=1}^{n}\Delta_i = 0$. If the prediction meets [[Predictions twice differentiable in the parameters]], then the difference between averaging the predictions and predicting from the averaged weights is

$$\frac{1}{n}\sum_{i=1}^{n} f(x; \theta_i) - f(x; \bar\theta) = O(\Delta^2), \qquad \Delta = \max_{1 \le i \le n} \lVert \Delta_i \rVert ,$$

where the constant in the order depends on the second derivatives of $f(x; \cdot)$ on the segment that contains the points. The difference between the predictions of two of the networks is instead of first order in $\Delta$.

```quote
Consider points $w_{i}$ proposed by FGE. These points are close in the weight space by design, and concentrated around their average $w_{\text{SWA}}=\frac{1}{n}\sum_{i=1}^{n}w_{i}$. We denote $\Delta_{i}=w_{i}-w_{\text{SWA}}$. Note $\sum_{i=1}^{n}\Delta_{i}=0$. Ensembling the networks corresponds to averaging the function values $\displaystyle\bar{f}=\frac{1}{n}\sum_{i=1}^{n}f(w_{i}).$ Consider the linearization of $f$ at $w_{\text{SWA}}$. $\displaystyle f(w_{j})=f(w_{\text{SWA}})+\left\langle\nabla f(w_{\text{SWA}}),\Delta_{j}\right\rangle+O(\|\Delta_{j}\|^{2}),$ where $\langle\cdot,\cdot\rangle$ denotes the dot product. Thus, the difference between averaging the weights and averaging the predictions $\displaystyle\bar{f}-f(w_{\text{SWA}})=\frac{1}{n}\sum_{i=1}^{n}\left(\left\langle\nabla f(w_{\text{SWA}}),\Delta_{i}\right\rangle+O(\|\Delta_{i}\|^{2})\right)$ $\displaystyle=\left\langle\nabla f(w_{\text{SWA}}),\frac{1}{n}\sum_{i=1}^{n}\Delta_{i}\right\rangle+O(\Delta^{2})=O(\Delta^{2}),$ where $\Delta=\max_{i=1}^{n}\|\Delta_{i}\|$. Note that the difference between the predictions of different perturbed networks is $\displaystyle f(w_{i})-f(w_{j})=\langle\nabla f(w_{\text{SWA}}),\Delta_{i}-\Delta_{j}\rangle+O(\Delta^{2}),$ and is thus of the first order of smallness, while the difference between averaging predictions and averaging weights is of the second order of
```

> [!notation]
> - $\Delta$ — the largest distance of a parameter vector from their average, $\max_i \lVert \theta_i - \bar\theta \rVert$.

## Proof

[[izmailov2018averaging]], Section 3.5. Expand each prediction around $\bar\theta$ to first order with the second-order remainder of Taylor's theorem, sum over $i$, and use $\sum_i \Delta_i = 0$. The linear terms cancel, which leaves the remainder of order $\Delta^2$.

## Remarks

- The statement is about one input at a time; a prediction that is a vector, such as a whole distribution over classes, needs the same argument on each of its coordinates.
- The source writes the parameters as `w`, the average as `w_{\text{SWA}}` and the deviation as `\Delta_i`; here they are $\theta$, $\bar\theta$ and $\Delta_i$.
- The approximation is local: the order hides a constant that involves the second derivative of the prediction, and it says nothing about how far the parameter vectors may lie apart before the second-order term is small.
- The source uses the expansion to argue that averaging the weights of [[Stochastic weight averaging (definition)|SWA]] approximates the ensemble of the networks, and checks the approximation on test predictions rather than proving that the ensemble and the average agree.