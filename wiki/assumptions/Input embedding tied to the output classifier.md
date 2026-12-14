---
type: assumption
axis: architecture
summary: "The input embedding of the model and the matrix of its output layer are one matrix, so a token's representation serves both to read the token in and to score it."
source: "[[press2017using]]"
locator: "Section 1"
review: draft
---

The model is a [[Softmax language model|softmax language model]] whose token vectors are those of the [[Embedding tying|tied embedding]] $\mathbf{Em} \in \mathbb{R}^{n_{\mathrm{voc}} \times m_{\mathrm{end}}}$: the state that the output layer reads has width $m_{\mathrm{end}}$, the input of token $v$ is the row $\mathbf{Em}_v$, and the score of token $v$ from that state $h$ is $\mathbf{Em}_v^\top h$. Nothing else of the model is fixed by this: the layers between the two ends are as they are, and the model may have as many of them as it likes.

```quote
In this case, $U$ and $V$ are of exactly the same size. [...] We call $U$ the input embedding, and $V$ the output embedding.
```

## Remarks

- The condition is on the two ends of the model only. A model that ties its layers across depth satisfies a different condition, and the two are independent: a transformer can tie its embeddings and have its own weights in every layer, or untie its embeddings and tie its layers. The Universal Transformer is of the second kind — it ties the self-attention and transition weights of one block across all its steps and says nothing about its input and output embeddings ([[dehghani2019universal]]) — and [[Embedding tying]] records the tying of the two ends.
- The source states it as a property of the language models it studies rather than as a restriction it imposes: the embedding matrix and the output matrix of those models have the same size by construction.
- Where the state that is read out is not of width $m_{\mathrm{end}}$ the condition fails. All the models of the source have the two widths equal, and the projection regularization it adds there is a regularizer, not a way to tie across different widths: it inserts a square matrix of the hidden width before the output embedding, adds a penalty on its norm to the loss of the small model without dropout, and lets the tied embedding be used with an adaptation under regularization ([[press2017using]]).
- The three-way tying of the source adds the input embedding of the encoder to the same matrix, over the union of the two vocabularies, which is the same condition imposed on a third matrix.
- It restricts the architecture, not the data, the objective or the algorithm: the same corpus and the same loss can be run with the two matrices separate or tied, and every experiment of [[press2017using]] does so.