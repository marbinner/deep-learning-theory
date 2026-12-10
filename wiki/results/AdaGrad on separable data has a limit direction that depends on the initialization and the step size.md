---
type: result
summary: "AdaGrad on linearly separable data with the exponential loss has a limit direction that depends on the initialization, the initial preconditioner and the step size, even when the step size is small."
rigor: proved
kind: theorem
provenance: published
source: "[[gunasekar2018characterizing]]"
locator: "Theorem 7"
assumes: ["[[Linear predictor]]", "[[Linearly separable data]]", "[[Exponential loss]]", "[[AdaGrad]]", "[[Infinite training time]]"]
independent-of: []
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

For a [[Linear predictor|linear classifier]] trained on linearly separable data with the exponential loss $\ell(\widehat{y}, y) = \exp(-\widehat{y} y)$, the direction in which [[AdaGrad]]'s iterate $w_t$ heads as $t \to \infty$ is not determined by the data alone. Gunasekar, Lee, Soudry and Srebro show that for any linearly separable data, any fixed bounded step size $\eta$ and any initialization $w_0$ and initial preconditioner $G_0$ satisfying $\frac{\eta}{2} \mathcal{L}(w_0) < 1$ and $\lVert G_0^{-1/4} x_n \rVert_2 \leq 1$ for every example, the components of $G_t$ stay bounded (Theorem 7); the paper then argues that hence the initialization, the initial preconditioner and the step size keep a non-vanishing contribution to the limit direction $\bar{w}_\infty = \lim_{t \to \infty} w_t / \lVert w_t \rVert$, whenever it exists.

```quote
Unfortunately, the following theorem shows that, the components of $\mathbf{G}_{(t)}$ matrix are bounded, and hence even for strict monotone losses, the initial conditions ${{w_{(0)}}},\mathbf{G}_{\left(0\right)}$ and step-size $\eta$ will have a non-vanishing contribution to the asymptotic behavior of $\mathbf{G}_{(t)}$ and hence to the limit direction $\bar{w}_{\infty}=\lim\limits_{t\to\infty}\frac{{w_{(t)}}}{\|{w_{(t)}}\|}$, whenever it exists. In other words, the implicit bias of AdaGrad does indeed depend on initialization and step-size.
```

> [!notation]
> - $\bar{w}_\infty$ — the direction the AdaGrad iterate heads in, if it has a limit; the diagonal preconditioning matrix $G_t$ is declared in [[AdaGrad]].

## Where it holds

The result holds under the conditions [[Linear predictor]], [[Linearly separable data]], [[Exponential loss]] and [[AdaGrad]], and it is a property of the exponential loss and of AdaGrad's preconditioner: the paper states it for a linear predictor and treats no other architecture, and it does not depend on the initialization beyond the boundedness conditions the theorem states. The theorem is about the *limit direction* of the iterate, not the iterate itself; the paper's statement of the conclusion is that the limit direction "does indeed depend on initialization and step-size", which is the negation of a robust bias.

## Why it matters

This is the negative companion of [[Mirror descent converges to the minimum Bregman divergence interpolator]] and [[Steepest descent in a norm converges to the maximum-margin separator of its ball]]: for those algorithms the limit is a single solution determined by the data, independent of the step size and the initialization. AdaGrad is the exception that shows the independence is not a general property of optimization. It answers the question [[Adam on separable data does not converge to the maximum-margin direction]] leaves open.

## Remarks

- The boundedness of $G_t$ is what the theorem uses; the paper does not prove it for every loss, only for the exponential loss on separable data.
- The theorem does not say *which* direction the limit is, only that it is not determined by the data alone.
- The result is stated for the full-batch AdaGrad of equation (13) of the paper, not for the stochastic variant; the paper does not report what happens with minibatches.
