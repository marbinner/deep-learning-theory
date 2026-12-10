---
type: result
summary: "A linear self-attention model of K layers, each given the weights of one gradient step on the squared error of the in-context examples, makes K gradient steps: its prediction on the query token is that of the linear model after K steps."
rigor: proved
kind: proposition
provenance: published
source: "[[vonoswald2023transformers]]"
locator: "Section 3.2"
uses: ["[[A linear self-attention layer implements one step of gradient descent]]", "[[Gradient descent (definition)]]"]
models: ["[[Linear regression]]"]
independent-of: [initialization, algorithm, regime]
review: draft
---

Let the tokens $e_j = (x_j, y_j)$, $j = 1, \dots, n$, carry the $n$ in-context examples of a [[Linear regression|linear regression]] task, let $e_{n+1}$ be the query token, and let the [[Linear attention model (definition)|linear attention model]] have $L$ layers. Give each layer the weights that [[A linear self-attention layer implements one step of gradient descent]] constructs, with the same learning rate $\eta$. Then after all $L$ layers the $y$-entry of the query token equals the prediction of the linear model after $L$ steps of [[Gradient descent|gradient descent]],

$$y_{n+1} + \sum_{k=1}^{L} \Delta A_k x_{n+1},$$

on the squared error loss of the examples, where $\Delta A_k$ is the weight change of step $k$. The construction is the one-layer construction stacked $L$ times, so each layer performs one further step.

```quote
The construction we put forth in Proposition 1, can be immediately stacked up over $K$ layers; in this case, the final prediction can be read out from the last layer as before by negating the $y$-entry of the last test token: [...] where $y_{k,N+1}$ are the test token values at layer $k$, and $\Delta y_{k,N+1}$ the change in the $y$-entry of the test token after applying the $k$-th step of self-attention, and $\Delta W_{k}$ the $k$-th implicit change in the underlying linear model parameters $W$.
```

## Proof

By stacking the construction of [[A linear self-attention layer implements one step of gradient descent]], in [[vonoswald2023transformers]], Section 3.2: each layer's key, query and value matrices and projection are those of the one-layer construction, and the update of layer $k$ adds $-\Delta A_k x_j$ to the $y$-entry of every token $j$.

## Remarks

- The statement says that such a model can be built; it does not say that training finds these weights. The empirical companion is [[Trained self-attention layers match the gradient-descent construction]], and trained models with more than one layer align better with GD++, the variant whose input transformation the authors hypothesize to be an iterative curvature correction, than with plain gradient descent.
- The source writes the query token with its $y$-entry set to $0$ in this section, so that the read-out of the last layer is exactly the $L$-step prediction; the one-layer construction initializes the $y$-entry of the test token to $-A_0 x_{n+1}$ and negates it after the layer. The source states the stacking with the read-out by negation in both places.
- The source writes `K` for the number of layers and `W` for the weight matrix of the linear model; this note writes $L$ and $A$, as [[A linear self-attention layer implements one step of gradient descent]] does.