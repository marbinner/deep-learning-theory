---
type: assumption
summary: The learning rate of a mini-batch step exceeds the critical learning rate of that batch, the stability threshold of the batch's tangent kernel.
axis: regime
source: "[[zhu2024catapults]]"
locator: "Section 3.3"
review: draft
---

For mini-batch [[Stochastic gradient descent (definition)|SGD]] with batch $X_{\mathrm{batch}}$ of $b$ training points, the learning rate $\eta$ of the step exceeds the critical learning rate of that batch,

$$\eta > \eta_{\mathrm{crit}}(X_{\mathrm{batch}}) \approx \frac{b}{\lVert K(X_{\mathrm{batch}})\rVert_2},$$

where $K(X_{\mathrm{batch}})$ is the [[Neural tangent kernel (definition)|tangent kernel]] evaluated on the batch. Because the critical learning rate of a batch is batch dependent, a fixed learning rate satisfies this condition on some batches and not on others, and the source reports that the spikes of the training loss occur exactly on the batches that satisfy it.

```quote
It is important to note that in mini-batch SGD the critical learning rate ${\eta_{\mathrm{crit}}}(X_{{\mathrm{batch}}})$ becomes batch dependent: for batches that have relatively large (small, respectively) $\norm{K_{\batch}}_{2}$, the corresponding critical learning rate ${\eta_{\mathrm{crit}}}(X_{{\mathrm{batch}}})$ is relatively small (large, respectively). Then, if ${\eta_{\mathrm{crit}}}(X_{\mathrm{batch}})$ of a given batch is smaller than the algorithmic learning rate $\eta$ of SGD, we expect a catapult will happen: an increase in the running training loss.
```

## Remarks

- The source approximates the critical learning rate of the whole dataset by $\eta_{\mathrm{crit}} \approx n/\lVert K\rVert_2$ for $n$ training points and the kernel norm $\lVert K\rVert_2$, exact for linear models and well approximated for wide networks trained below the critical learning rate (its Section 2); the batch version replaces $n$ by the batch size $b$ and the kernel by the batch kernel.
- This is the batch-level version of [[Learning rate above the initial stability threshold]], which bounds the learning rate of full-batch gradient descent by the curvature at initialization; here the threshold moves with the batch, and the condition is what triggers a spike rather than what the whole run holds under.
- The source verifies the condition experimentally: with batch size one and the learning rate set above the critical learning rate for only one training example, the loss spikes only when the gradient is computed on that example (its Figure 5).