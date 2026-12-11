---
type: definition
kind: object
family: routing
summary: "A sparse expert layer that routes each token to one expert by solving a linear assignment problem in which every expert receives an equal number of tokens, with no balancing loss and no capacity factor."
axis: architecture
source: "[[lewis2021base]]"
locator: "Section 3"
routing: token-choice
top-k: 1
load-balancing: other
shared-experts: no
review: draft
---

A **BASE layer** is a sparse expert layer that assigns each token of a sequence to exactly one expert, by solving a balanced linear assignment problem, so that the load of the experts is even by construction and no balancing loss or capacity factor is needed. In a layer with $E$ experts, a sequence of $T$ tokens with representations $h_t$, expert embeddings $u_e \in \mathbb{R}^{d}$ and position-wise expert functions $g_e$, the assignment index $a_t \in \{0, \dots, E\}$ of each token is chosen during training to maximize the total token–expert affinity with every expert receiving the same number of tokens,

$$\text{maximize} \sum_{t} h_t^\top u_{a_t} \qquad \text{subject to} \quad \forall e: \sum_{t} \mathbf{1}\{a_t = e\} = \frac{T}{E},$$

solved with the auction algorithm; at test time each token is instead sent greedily to its highest-scoring expert. The layer then returns, for each token, the value

$$\mathrm{sigmoid}\bigl(h_t^\top u_{a_t}\bigr) \, g_{a_t}(h_t) + h_t,$$

a soft mixing of the expert output into the residual stream: if the expert improves the token's prediction, gradient descent raises its affinity $h_t^\top u_{a_t}$, and an expert learns to specialize on the kinds of tokens for which it is most useful.

> [!notation]
> - $E$ — the number of experts of a BASE layer.
> - $T$ — the number of tokens of the sequence the layer is given.
> - $h_t$ — the representation of token $t$.
> - $u_e$ — the embedding of expert $e$, a vector in $\mathbb{R}^{d}$.
> - $g_e$ — the position-wise function of expert $e$, in practice a stack of residual feed-forward layers.
> - $a_t$ — the index of the expert to which token $t$ is assigned.
> - $e$ — the index of an expert, from $1$ to $E$.
> - $\mathrm{sigmoid}$ — the logistic function $x \mapsto 1/(1 + \exp(-x))$, applied to a scalar.

```quote
BASE layers contain $E$ experts, each defined by a position-wise function $f_{e}(\cdot)$ and an expert embedding $w_{e}\in R^{D}$, where $D$ is the model dimension. [...] Given $T$ tokens with representations $h_{t}$ and $E$ experts with embeddings $w_{e}$, we assign each token to an expert via the assignment index $a_{t}\in 0..E$: [...] During training, we assign an equal number of tokens to each expert, so that each worker is fully utilized and each worker takes about the same time to finish its assigned load. [...] At test time, it is not possible to use the assignment strategy described in §3.2.1, as balancing the assignment leaks information about tokens in the future context. Instead, we simply greedily assign the one best expert.
```

## Remarks

- The source writes the embedding as `w_{e}\in R^{D}` with `D` the model dimension, which this note writes as $u_e$ in $\mathbb{R}^{d}$, $d$ the input dimension, because the wiki's $w$ is the weight vector of one unit and its $f$ is the function a model computes; it writes the expert function as `f_{e}(\cdot)` and this note writes it $g_e$. It writes the assignment index as `a_{t}\in 0..E`, and the mixing weight as `\sigma(h_{t}\cdot w_{a_{t}})`, where `\sigma` here is the logistic sigmoid, not a standard deviation, so this note writes it `\mathrm{sigmoid}`. The dot product is written `h_{t}\cdot w_{a_{t}}` in the source and as $h_t^\top u_{a_t}$ here.
- Balancing happens during training: each worker solves an assignment problem over its own tokens and sends $T/E$ tokens to each other worker, after a random shuffle of tokens between workers. At test time the balanced assignment is not used, because it leaks information about tokens in the future context; each token is instead greedily assigned the one best expert, and unbalanced assignments are less efficient.
- The auction algorithm of Bertsekas (1992) is run for at most 100 iterations, after which the implementation switches to a greedy algorithm to mitigate the worst-case performance.
- The assignment is balanced by algorithm rather than by a loss: the source reports that the top-1 assignment the trained model learns at test time is less balanced than the assignments of models with an explicit balancing loss, but more balanced than the second expert of a sparsely-gated mixture of experts.
- The source compares the routing method with a sparsely-gated mixture of experts and with [[Switch routing]], and places it among the sparse expert layers of [[Sparsely-gated mixture of experts]].
