---
type: assumption
summary: In float32 cross-entropy computation, the softmax normaliser absorbs the other classes, so the loss and correct-class gradient round to zero while wrong-class gradients need not.
axis: algorithm
source: "[[liu2026glitching]]"
locator: "Section 3.1, Definition 3.1 and Definition 3.2"
review: draft
---

In float32 cross-entropy computation, suppose the correct-class logit exceeds the other logits by more than the logit-margin threshold $23\log 2 \approx 16$, so that the softmax normaliser $Z$ rounds to the correct-class logit $z_r$. Then the loss rounds to zero, the gradient with respect to the correct-class logit is exactly zero, and the gradients with respect to the incorrect-class logits are small but need not vanish. The source calls this Softmax Collapse and attributes the phenomenon to [[prieto2025grokking]].

```quote
Under absorption error (where $Z=z_{r}$), the gradient for the logit of correct class $r$ becomes strictly zero:

$$g_{r}=\hat{y}_{r}-y_{r}=e^{z_{r}-Z}-1=e^{z_{r}-z_{r}}-1=0$$

At this point, the loss also becomes $-\log(\hat{y}_{r})=0$.
However, for incorrect classes $k\neq r$, the gradients remain small but non-zero ($g_{k}=e^{z_{k}-z_{r}}\neq 0$).
```

> [!notation]
> - $Z$ — the log-sum-exp normaliser of the softmax, which the source also writes as the logarithm of the normaliser.
> - $z_k$ — the logit of class $k$, with $z_r$ the logit of the correct class $r$.
> - $g_k$ — the gradient of the loss with respect to $z_k$.
> - $r$ — the index of the correct class.

## Remarks

- The condition is a numerical property of evaluating the cross-entropy loss in finite precision, not a property of the exact loss function or of the optimizer; it is placed on `algorithm` to record the finite-precision computation in training.
- For float32 the source gives 24 mantissa bits, absorption threshold $2^{-23}\approx 1.19\times 10^{-7}$, and logit margin $23\log 2\approx 16$ (Section 3.1). [[prieto2025grokking]] defines the same phenomenon in its Definition 3 and Equation (4).
