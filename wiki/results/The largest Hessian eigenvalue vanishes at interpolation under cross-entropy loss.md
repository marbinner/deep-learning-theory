---
type: result
summary: Under cross-entropy loss, if a network converges to an interpolation solution and its derivatives are locally bounded, the largest eigenvalue of the Hessian converges to zero.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2026glitching]]"
locator: "Theorem A.1, Appendix A.2.1"
assumes: ["[[Cross-entropy loss]]", "[[Predicted probabilities converge to the one-hot labels]]", "[[Logits have locally bounded first and second derivatives]]"]
independent-of: [data, target, initialization, algorithm, regime]
quantity: ["[[Sharpness (definition)]]"]
contradicts: ["[[The adaptive denominator makes the last-layer norm growth stall at high curvature]]"]
about: ["[[Slingshot mechanism]]", "[[Edge of stability]]"]
review: draft
---

Let $\theta$ be the parameters of a neural network with output logits $z(\theta, x)$ on a classification task with [[Cross-entropy loss|cross-entropy loss]]. Suppose each training example's predicted probability vector converges to its one-hot label, and the logits have locally bounded derivatives. Then the [[Sharpness (definition)|sharpness]] of the loss, the largest Hessian eigenvalue $\lambda_{\max}(H)$, converges to zero.

The source concludes that late in training the optimization operates far below the gradient-descent stability threshold $2/\eta$, and that the instability observed in that phase does not arise from the curvature of the loss landscape.

> [!notation]
> - $z(\theta, x)$ — the vector of output logits of the network with parameters $\theta$ on input $x$.

```quote
Consider a neural network with parameters $\theta\in\mathbb{R}^{d}$ and output logits $z(\theta,x)\in\mathbb{R}^{K}$.
For a classification task with Cross-Entropy loss $\mathcal{L}$,
if the model converges to an interpolation solution (i.e., the predicted probability vector $\hat{y}$ converges to the one-hot label $y$),
then the maximum eigenvalue of the Hessian matrix $\lambda_{\max}(H_{\theta})$ converges to 0,
provided that the derivatives of the network are locally bounded.
[...]
Consequently, the optimization operates far below the stability threshold $2/\eta$ during the late training phase,
implying that the instability does not arise from the curvature of the loss landscape.
```

## Proof

The source proves the theorem in Section C.4. It decomposes the parameter Hessian into a generalized Gauss-Newton term and a residual term. For cross-entropy loss, the Hessian with respect to the logits has trace $1-\lVert\hat y\rVert^2$, which tends to zero as $\hat y$ tends to a one-hot vector; a locally bounded logit Jacobian then makes the Gauss-Newton term vanish. The residual term is a weighted sum of second derivatives of the logits with weights $\hat y-y$, which tend to zero, so local boundedness of the second derivatives makes that term vanish as well.

## Remarks

- The condition is convergence of the predicted probability vector to the one-hot label, stronger than merely predicting the correct class. Under hard-label cross-entropy this is how the source reads interpolation, and the note [[Predicted probabilities converge to the one-hot labels]] states it separately.
- The theorem has no condition on the data distribution, target, initialization, optimizer or training regime; its only assumptions are on the loss, the limit of the predictions and the local regularity of the network.
- Under the theorem's conditions the sharpness tends to zero rather than rising to a threshold, and the source says the late instability does not arise from the curvature of the loss landscape.
- The source also shows that, provided the Jacobian remains bounded away from zero, label smoothing replaces the one-hot limit by a soft target and leaves the largest Hessian eigenvalue positive (Section C.4.3), which shows where the assumption on predicted probabilities is used.
