---
type: result
summary: On a bounded input of example–label pairs, a multi-head self-attention with skip connections and attached linear layers approximates one step of gradient descent on the empirical loss of any continuously differentiable convex loss.
rigor: proved
kind: theorem
provenance: published
source: "[[hu2025universal]]"
locator: "Theorem 4.1"
assumes: ["[[Soft attention]]"]
independent-of: [data, target, initialization, algorithm, regime]
uses: ["[[Gradient descent (definition)]]", "[[In-context learning (definition)]]"]
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]", "[[In-context learning]]"]
review: draft
---

Let $l$ be any continuously differentiable convex loss on $(w^\top x_i, y_i)$ — the paper states its result for any `C^1` loss and proves it for convex ones; see Remarks — and let the input $X$ be the sequence of example–label pairs $(x_i, y_i)$ together with the weight vector $w$ and the constant $1$, as in the in-context learning formulation of [[hu2025universal]], bounded. Then there is a multi-head self-attention with skip connections, each attached with a linear layer, whose output — within $\varepsilon$ in the $L_\infty$ norm — is the input with the third row replaced by $w - \eta\nabla L(w)$ repeated, where $\eta$ is a learning rate and $L$ is the empirical loss on the given pairs — the sum $\sum_i l(w^\top x_i,y_i)$ of Theorem 4.1 and the mean $\frac1n\sum_i l(w^\top x_i,y_i)$ of its restatement Theorem E.8; the two differ by the constant factor $1/n$, which rescales $\eta$ and does not change the step direction. The attention performs one step of [[Gradient descent (definition)|gradient descent]] on the loss in its forward pass: the input carries the pairs, and the output carries the updated weights, so the layer is an in-context learner of the models the step fits.

```quote
Let $l:\mathbb{R}\times\mathbb{R}\to\mathbb{R}$ be any $C^{1}$ loss function defined on $(w^{\top}x_{i},y_{i})$. With input $X$ in the form of Definition 4.1, when $X$ is bounded, there exists a multi-head self-attention ${\rm Attn_{m}}$ with skip connections and each attached with a linear layer, such that for any $\epsilon>0$, irrelevant of $X$, we have

$\displaystyle\left\|{\rm Attn}_{m}\circ A(X)-\begin{bmatrix}x_{1}&\cdots&x_{n}\\
y_{1}&\cdots&y_{n}\\
w-\eta\nabla L(w)&\cdots&w-\eta\nabla L(w)\\
1&\cdots&1\end{bmatrix}\right\|_{\infty}\leq\epsilon,$

where $\eta$ denotes the learning rate and $L(w):=\sum_{i=1}^{n}l(w^{\top}x_{i},y_{i})$ is an empirical loss upon the given input-output pairs.
```

## Proof

Theorem 4.1 of [[hu2025universal]], proved in their Appendix B and Section E.10. The proof uses the interpolation-selection mechanism of Theorem 3.1: the softmax attention approximates a generalized ReLU by selecting among interpolation points of the output range, which lets it approximate the gradient $\nabla L(w)$ of the empirical loss, a sum over the $n$ pairs, and hence one step of gradient descent.

## Remarks

- The statement approximates one step of gradient descent, not the whole training: stacking the layer gives further steps, but each step is a separate pass of the construction.
- The loss: the statement of Theorem 4.1 (and of its Appendix B restatement, Theorem B.2) says "any `C^1` loss function", but the paper's prose says it demonstrates in-context gradient descent "on convex loss functions", and the detailed proof's own statement (Theorem E.8, a restatement of Theorem B.2) restricts $l$ to be `C^1` convex. The result is therefore stated here for a continuously differentiable convex loss. The paper extends it to ridge regression and generalized linear models — it names "ridge, GLM and lasso loss functions" as examples — which are instances of the convex class. The two statements also disagree on the empirical loss: Theorem 4.1 writes $L(w):=\sum_{i=1}^{n}l(w^{\top}x_{i},y_{i})$ and Theorem E.8 writes $L(w):=(1/n)\sum_{i=1}^{n}l(w^{\top}x_{i},y_{i})$; they differ by the constant factor $1/n$, so the step direction is the same and only the effective step size changes.
- The input is required to be bounded; the construction does not require the inputs to lie in a unit ball.
- The construction uses softmax attention, skip connections and attached linear layers; the earlier ReLU-attention result of Bai et al. (2024), which the source extends, needed feed-forward layers to facilitate the same computation.
- Like every result on this page, it says the weights exist, not that training finds them; the paper's own experiments measure the predicted error decay on synthetic tasks.

> [!notation]
> - $\varepsilon$ — the approximation accuracy the theorem reaches.
> - $A$ — a linear transformation of the construction: one of the two placed before and between the attention layers, or the one attached to the attention itself.
