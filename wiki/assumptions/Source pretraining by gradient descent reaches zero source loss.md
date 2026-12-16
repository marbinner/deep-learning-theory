---
type: assumption
summary: Starting from a random initialization, gradient descent on the source population squared loss reaches parameters with zero source loss.
axis: algorithm
source: "[[lee2022surgical]]"
locator: "Section 3.2, Pretraining"
review: draft
---

Starting from the random initialization of [[Random Gaussian initialization before source pretraining]], source pretraining runs gradient descent on the source population squared loss $L_{\mathrm{src}}$ and reaches pretrained parameters with $L_{\mathrm{src}} = 0$.

> [!notation]
> - $L_{\mathrm{src}}$ — the source population squared loss.

```quote
We then run gradient descent on $L_{\mathsf{src}}(v,B)$ to obtain $\hat{v}_{\mathsf{src}},\hat{B}_{\mathsf{src}}$, which we assume minimizes the source loss: $L_{\mathsf{src}}(\hat{v}_{\mathsf{src}},\hat{B}_{\mathsf{src}})=0$.
```

## Remarks

- The source states this in the pretraining step of Section 3.2 and uses the exact zero-source-loss pretrained parameters as the starting point of both fine-tuning gradient flows.
- This condition is used in [[First-layer tuning beats full fine-tuning with a small target sample under gradient flow]].
