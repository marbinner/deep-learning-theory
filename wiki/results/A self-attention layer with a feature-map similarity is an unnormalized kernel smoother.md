---
type: result
summary: "One step of gradient descent through a single linear self-attention layer, started from a zero weight matrix, is exactly nonparametric kernel smoothing of the in-context labels."
rigor: proved
kind: proposition
provenance: published
source: "[[vonoswald2023transformers]]"
locator: "Appendix A.8, Eq. (46)"
assumes: ["[[Linear attention model (definition)]]", "[[Zero weight matrix in the layer's underlying linear model]]", "[[Squared loss]]"]
independent-of: [data, target, algorithm, regime]
uses: ["[[A linear self-attention layer implements one step of gradient descent]]"]
models: ["[[Linear attention model]]"]
review: draft
---

Let the tokens $e_j = (x_j, y_j)$, $j = 1, \dots, n$, carry the $n$ in-context examples of a [[Linear regression|linear regression]] task, and let a map $g$ transform each input $x_j$ before the layer acts on it. Let a [[Linear attention model (definition)|linear attention layer]] with weights constructed as in [[A linear self-attention layer implements one step of gradient descent]] act on the transformed tokens, and let the weight matrix $A$ of the underlying linear model be initialized at zero; the step is one step of [[Gradient descent|gradient descent]] on the squared error $L(A) = \frac{1}{2n}\sum_{i=1}^{n}\lVert A g(x_i) - y_i \rVert^2$ of the linear model on the transformed inputs. Then the prediction on a query token $x'$, after one layer update and the read-out by negation, is

$$\hat{y} = \frac{\eta}{n} \sum_{i=1}^{n} y_i \, g(x_i)^\top g(x') = \sum_{i=1}^{n} y_i \, K(x_i, x'), \qquad K(x, x') = \frac{\eta}{n} \, g(x)^\top g(x') ,$$

an unnormalized Nadaraya–Watson kernel smoother over the in-context data, with the kernel $K$ induced by $g$. The same view holds without the MLP ($g$ the identity) and, with a softmax attention layer, holds approximately: the authors write the softmax scores as the linear scores plus an offset proportional to a factor that depends on all the tokens.

```quote
Interestingly, when choosing $W_{0}=0$, we furthermore see that a single self-attention layer or Transformer block can be regarded as doing nonparametric kernel smoothing $\hat{y}=\sum_{i=1}^{N}y_{i}k(x_{i},x_{\text{test}})$ based on the data given in-context (Nadaraya, 1964; Watson, 1964). [...] Thus, implementing one step of gradient descent through a self-attention layer (w/wo softmax nonlinearity) is equivalent to performing kernel smoothing estimation. We however argue that this nonparametric kernel smoothing view of in-context learning is limited, and arises from looking only at a single self-attention layer.
```

> [!notation]
> - $g$ — the map that transforms each input before the layer acts on it: an MLP with a residual connection, or the identity.

## Proof

By Eq. (46) of [[vonoswald2023transformers]], Appendix A.8: one gradient step of the linear model started at $A = 0$ changes each label by $-\Delta A\, x_i$ with $\Delta A = -\eta \nabla_A L(0)$, and the layer reproduces this change on every token, so the read-out of the query token is $\frac{\eta}{n}\sum_i y_i\, g(x_i)^\top g(x')$: the gradient of $L$ at $A = 0$ is $-\frac{1}{n}\sum_i y_i\, g(x_i)^\top$. The softmax case is the expansion of Eqs. (47)–(50) of their Appendix A.9.

## Remarks

- The construction needs the weights of [[A linear self-attention layer implements one step of gradient descent]] and the initialization $A_0 = 0$; it is a statement about what such a layer can compute, not about what training finds. The empirical companion is [[Trained self-attention layers match the gradient-descent construction]].
- Eq. (46) of the source writes the prediction without the factor $\eta/n$, as `\sum_i y_i m(x_i)^T m(x_test)`, although the loss it defines just before carries `1/(2N)` and its step the learning rate. The factor is kept here, as one step on that loss gives it; without it the formula holds only for $\eta = n$. It does not change the reading as a kernel smoother, since a constant factor of the kernel is part of the kernel.
- The kernel is unnormalized: the prediction is a weighted sum of the labels, not a weighted average. Normalized variants of attention keep a denominator, as [[katharopoulos2020transformers]] write, and [[tsai2019transformer]] read the softmax attention layer itself as a kernel smoother with the attention scores as the kernel.
- The authors themselves call this view limited: it arises from looking at a single layer, and deeper transformers perform further gradient steps, [[Stacked linear self-attention layers perform further gradient steps]], so the smoother describes one layer's estimate, not the whole model's in-context learning.
- The source writes `W` for the weight matrix this note calls $A$, `k` for the kernel this note calls $K$, and `m` for the map this note calls $g$.
