---
type: result
summary: A one-head attention layer can be given weights that copy the label of the next token into the current token, producing the paired input-label tokens that the gradient-descent construction needs.
rigor: proved
kind: proposition
provenance: published
source: "[[vonoswald2023transformers]]"
locator: "Proposition 3 and Appendix A.5"
uses: ["[[A linear self-attention layer implements one step of gradient descent]]"]
review: draft
---

Let the tokens alternate between an input and a label, $e_{2j} = (x_j)$ and $e_{2j+1} = (0, y_j)$, with a zero vector of the remaining coordinates and a positional encoding concatenated to each token. Then a one-head linear or softmax attention layer can be given key, query and value matrices and a projection such that one layer update replaces the positional encoding of a token by the label of the next token: a token that carried $x_j$ comes to carry $(x_j, y_{j+1})$.

These are the paired input-label tokens that the construction of [[A linear self-attention layer implements one step of gradient descent]] acts on.

```quote
one can construct key, query and value matrix $W_{K},W_{Q},W_{V}$ as well as the projection matrix $P$ such that all tokens $e_{j}$ are transformed into tokens equivalent to the ones required in proposition 1. [...] This means that a token replaces its own positional encoding by coping the target data of the next token to itself leading to $e_{j}=(x_{j/2},0,y_{j/2+1})$, with slight abusive of notation. [...] Note that then simply $K^{T}W_{Q}e_{j}=p_{j+1}$ i.e. it chooses the $j+1$ element of $V$ which stays $p_{j+1}$ if we apply the softmax operation on $K^{T}q_{j}$.
```

## Proof

By construction, in [[vonoswald2023transformers]], Proposition 3 and Appendix A.5. The projection is the identity, the value matrix carries the difference between the label of the next token and the positional encoding, and the key and query matrices select that position, so that the attention weight on the next token is one; with the softmax operation, the element of the value matrix at the next token is the one the update takes.

## Remarks

- The paper trains a two-layer model on this alternating token layout and reports that the first layer becomes sensitive to the next token before the loss reaches that of one gradient step, and that the model matches one gradient step rather than two (Section 4 and Figure 5).
- In that experiment the authors were not able to train the Transformer with linear self-attention layers, and used softmax attention in the first layer.
