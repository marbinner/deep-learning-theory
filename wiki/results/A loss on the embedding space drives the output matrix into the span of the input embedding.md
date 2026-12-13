---
type: result
summary: At a temperature that tends to infinity, with the augmented loss as the whole loss, zero training loss and no output bias, that loss drives the output matrix of a language model into the span of the transposed input embedding.
rigor: proved
kind: theorem
provenance: published
source: "[[inan2017tying]]"
locator: "Section 4, Eqs. (4.3) to (4.5), and Section 6.2, Figure 1"
architectures: ["[[Recurrent networks]]"]
independent-of: [initialization, regime]
review: draft
---

Let $\mathbf{Ie}$ be the input embedding of a recurrent language model and $\mathbf{Wo}$ its output matrix, with the input embedding and the hidden state of the same width and the output bias zero, and let the augmented term be the whole loss the model minimises. If the temperature $\tau$ of the loss augmentation tends to infinity, the training loss is zero, and $\mathbf{Wo}$ and $\mathbf{Ie}$ are of full rank with more linearly independent hidden states than the width, then the column space of $\mathbf{Wo}$ is the column space of $\mathbf{Ie}^\top$: there is a matrix $\mathbf{A}$ with $\mathbf{Wo} = \mathbf{Ie}^\top \mathbf{A}$, and the model computes the same logits as one that ties $\mathbf{Wo} = \mathbf{Ie}^\top$ and maps the hidden state by $\mathbf{A}$. The measurement of the source agrees: the distance between the subspace spanned by the rows of $\mathbf{Ie}$ and the one spanned by the columns of $\mathbf{Wo}$ falls from almost $1$ with no augmentation to about $0.06$ when only the augmented term is used at temperature $10$, and stays small at a temperature as low as $2$.

```quote
Provided that $W$ and $L$ are full rank matrices and there are more linearly independent examples of $h_{t}$’s than the embedding dimension $d$, we get that the space spanned by the columns of $L^{T}$ is equivalent to that spanned by the columns of $W$. [...] In other words, by reusing the embedding matrix in the output projection layer (with a transpose) and letting the neural network do the necessary linear mapping $h\rightarrow Ah$, we get the same result as we would have in the first place. [...] The computed distance between the subspaces is $1$ when they are orthogonal, and $0$ when they are the same. [...] With no loss augmentation ($\beta=0$), the distance is almost $1$, and as more and more augmented loss is used the distance decreases rapidly, and eventually reaches around $0.06$ when only augmented loss is used.
```

> [!notation]
> - $\mathbf{Ie}$ — the input embedding matrix; the source writes it `L`.
> - $\mathbf{Wo}$ — the output matrix of the output projection layer; the source writes it `W`.
> - $\mathbf{A}$ — the matrix that maps the hidden state, so that $\mathbf{Wo} = \mathbf{Ie}^\top \mathbf{A}$.
> - $\tau$ — the temperature of the augmented loss.
> - $m_{\mathrm{end}}$ — the width of the embedding, which equals the width of the hidden state.

## Proof

The source proves the limit in Section 4. With the augmentation written at temperature $\tau$ and the training loss zero, the source first approximates the exponential of the logits by its first order around zero (Equation 4.1) and then assumes that the inner product of the state with a column of the input embedding averages to zero (Equation 4.2); with both, the gradient of the augmented loss with respect to the logits of the model tends, after rescaling by $\tau^2 n_{\mathrm{voc}}$, to the difference of the logits of the model and those of the target built from the embedding space, so a stationary point matches one to the other, which with zero loss means that the logits of the model equal those of the target for every training example. Full rank and enough independent hidden states make the two column spaces equal, and $\mathbf{A}$ is the matrix of that equality. The proof is a limit statement: the paper says the scenario "could be difficult to exactly replicate in practice".

## Remarks

- The conditions are the ones the source states: infinite temperature, zero training loss, zero output bias, the input embedding and the hidden state of the same width, and the augmented loss as the whole loss. The derivation takes the limit after a first-order approximation of the exponential and an assumption that the inner product of the state with a column of the input embedding averages to zero. The measurement trains with the augmented loss only, without regularization and with every row of the input embedding of norm one, which is not the setup of the perplexity results of the same paper.
- The conclusion is about a subspace, not about a matrix: $\mathbf{Wo} = \mathbf{Ie}^\top \mathbf{A}$ allows a linear map in between, and it is that map that ties to the identity when the two matrices are set equal ([[Embedding tying]]).
- The result is the paper's argument that tying is not only a regularizer but the choice the augmented loss drives the model to. The measurement is of a model trained with the augmented loss and untied matrices, so it does not say what happens when the matrices are tied from the start.
- The theorem's setting is a model whose two matrices are separate: the tying is what the analysis derives, not a condition it holds under, so the note states no architecture condition on a tied model. The source states that the loss is the cross entropy of the output and that the parameters are found by stochastic gradient descent; the derivation is carried out through that gradient, so the note records neither the algorithm nor the data as independent of the result. The input embedding and the hidden state are of the same width, the output bias is zero, and the augmented loss is the whole loss, which is what the statement takes.
- The measurement is averaged over ten runs of one architecture on one corpus — a randomly chosen sequence of 20,000 words of the Penn Treebank training set — and the subspace metric is the relative residual norm of the projection of one matrix onto the other.