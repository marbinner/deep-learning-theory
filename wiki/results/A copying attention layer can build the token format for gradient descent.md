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

## Proof

By construction, in [[vonoswald2023transformers]], Proposition 3 and Appendix A.5. The projection is the identity, the value matrix carries the difference between the label of the next token and the positional encoding, and the key and query matrices select that position, so that the attention weight on the next token is one. The construction works for softmax attention as well as for linear attention because the softmax puts all of its weight on that token.

## Remarks

- The paper trains a two-layer model on this alternating token layout and reports that the first layer becomes sensitive to the next token before the loss reaches that of one gradient step, and that the model matches one gradient step rather than two (Section 4 and Figure 5).
- In that experiment the first layer had to use softmax attention, not linear attention.
