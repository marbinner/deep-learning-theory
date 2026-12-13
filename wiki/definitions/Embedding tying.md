---
type: definition
kind: object
axis: architecture
summary: "A language model whose input embedding and output classifier are one matrix, so the same vector represents a token when it is read in and when it is predicted."
source: "[[press2017using]]"
locator: "Section 1 and Section 3"
review: draft
---

A **tied embedding** language model is a [[Softmax language model|softmax language model]] in which the matrix that turns a token into the vector the network reads and the matrix that turns the network's state into a score for every token are one matrix $\mathbf{Em} \in \mathbb{R}^{n_{\mathrm{voc}} \times m_{\mathrm{end}}}$: the input of token $v$ is the row $\mathbf{Em}_v$, and the score of token $v$ from the state $h$ that the output layer reads is $\mathbf{Em}_v^\top h$. An **untied** model of the same shape has two matrices, $\mathbf{Em}$ for the input and $\mathbf{Ot}$ for the output, and the score of $v$ from $h$ is $\mathbf{Ot}_v^\top h$. Tying is the equality $\mathbf{Ot} = \mathbf{Em}$, and it needs the state that is read out to have the same width as the embedding, which the source states as a property of the models it studies.

```quote
We call $U$ the input embedding, and $V$ the output embedding. [...] By tying the two embeddings together, i.e., enforcing $U=V$, the joint embedding evolves in a more similar way to the output embedding than to the input embedding of the untied model. [...] In tied NNLMs, we set $U=V=S$. The update for each row in $S$ is the sum of the updates obtained for the two roles of S as both an input and output embedding.
```

> [!notation]
> - $n_{\mathrm{voc}}$ — the number of tokens of the vocabulary: the number of rows of $\mathbf{Em}$.
> - $m_{\mathrm{end}}$ — the width of the two ends of the model: the number of columns of $\mathbf{Em}$, and the dimension of the state the output layer reads.
> - $\mathbf{Em}$ — the embedding matrix, one row per token of the vocabulary.
> - $\mathbf{Ot}$ — the output classifier matrix of an untied model, one row per token.
> - $h$ — the state of the network that the output layer reads.

## Remarks

- The source writes the two matrices `U` and `V`, the tied one `S` and the vocabulary size `C`, as code, because the training sample is written $S$ in this wiki's notation ([[Notation]]); this note writes $\mathbf{Em}$ and $\mathbf{Ot}$ for the two matrices and $n_{\mathrm{voc}}$ for the number of tokens, and $m_{\mathrm{end}}$ for the width of the two ends, which is the width of a hidden layer where the last layer of the model is the one that is read out.
- Tying is about the two matrices at the two ends of the model. A model with tied embeddings may have its own weights in every layer between them; it is a different tying, recorded on [[Looped transformers]] and in [[Deep equilibrium models]], when what is shared is the block of the stack.
- The papers that use the trick for language modelling and translation call it the weight tying trick or the reuse of the embeddings. [[inan2017tying]] and [[pappas2018beyond]] write it as the equality of the classifier matrix with the transposed input embedding, and [[gao2019representation]] names it the weight tying trick without writing an equality of its own.
- The equality needs the state that is read out to have the width of the embedding. Where it does not, the capacity of the output layer can no longer be set independently of that width, which the source of the structure-aware output layer names as one of the three limits of tying ([[pappas2018beyond]]).
- Tying is one point of a family that ranges from no sharing to hard equality of the parameters. A joint input-output embedding is the same output layer with a learned map in between, and reduces to tying when that map is the identity ([[pappas2018beyond]]).
- The catalogue of trained models records the property as `tied-embeddings`, where the source of the model states it and empty where none does, so whether a given model ties is a fact about its weights and not about its paper.