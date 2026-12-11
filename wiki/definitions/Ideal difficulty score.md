---
type: definition
kind: quantity
summary: The loss of the optimal hypothesis on one example, taken as the measure of how hard that example is for the learning problem.
source: "[[weinshall2020theory]]"
locator: "Section 2, Eq. (1)"
review: draft
---

The **ideal difficulty score** of an example $(x, y)$ is its loss under the hypothesis that minimizes the expected loss, passed through a fixed monotonic function:

$$\Psi(x, y) = \zeta\bigl(\ell(f^\star(x), y)\bigr),$$

where $f^\star$ is the hypothesis that minimizes the risk $R$, $\ell$ is the loss, and $\zeta$ is a fixed monotonic function. The paper uses the square root of the squared loss for linear regression and the identity for the hinge loss. It calls the same quantity the **global difficulty** score, and contrasts it with the **local difficulty score**, the same function applied to the loss $\ell(f(x), y)$ of the current hypothesis $f$.

```quote
Let $\bar{h}=\underset{h}{\arg\min}\;L_{\mathcal{D}}(h)$, then the Ideal Difficulty Score of example ${\mathbf{X}}$ is defined as [...] $\Psi({\mathbf{X}})=g(L({\mathbf{X}},\bar{h}))$ [...] where $g()$ is a monotonic function.
```

> [!notation]
> - $\Psi$ — the ideal difficulty score of an example.
> - $\zeta$ — the fixed monotonic function through which the loss of the optimal hypothesis is read as a difficulty.

## Remarks

- The paper writes the optimal hypothesis as `h̄`, the loss as `L`, and the monotonic function as `g`; this note writes them $f^\star$, $\ell$ and $\zeta$, the wiki's symbols for the target and the loss.
- The score is *ideal* because it uses the optimal hypothesis, which a learner does not know. The paper uses it as the definition against which a practical ranking is judged, and notes that a curriculum based on it is not directly available (Section 1).
- The local difficulty score is a different quantity: it is the loss of the current hypothesis, and it changes during training. Theorem 3.7 of the source fixes the ideal score and varies the local one.
