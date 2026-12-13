---
type: result
summary: In an untied recurrent language model only the row of the current input word is updated in the input embedding at each step, while the output embedding updates every row; tying them gives every row an update at every step.
rigor: heuristic
provenance: published
source: "[[press2017using]]"
locator: "Section 3"
assumes: ["[[Input embedding tied to the output classifier]]"]
architectures: ["[[Recurrent networks]]"]
independent-of: [data, target, initialization, regime]
review: draft
---

Write $\mathbf{Em}$ for the input embedding of a recurrent language model and $\mathbf{Ot}$ for its output embedding, with one row per token and the score of token $v$ from the state $h$ equal to the inner product of the two. Under one step of gradient descent on the [[Cross-entropy loss|cross-entropy loss]], the row of $\mathbf{Em}$ of a token $k$ that is not the input word has zero gradient, so it is not updated, and only the row of the input word moves. Every row of $\mathbf{Ot}$ is updated, the row of the target with a term that is negative and the others with a term proportional to the probability the model gives them. When the two matrices are tied to one matrix, every row of it receives the update of the output role, and the row of the input word receives besides a term from the input role, which is the one that dominates there: the term of the output role grows with the probability the model gives the input word, which is expected to be close to zero since a word seldom appears twice in a row, and the source verified the low probability experimentally. The tied matrix is therefore closer to the output embedding of the untied model than to its input embedding, which the source measures: the Spearman correlation of the tied embedding with the output embedding is $0.77$ in the large model and $0.65$ in the small one, against $0.45$ and $0.31$ with the input embedding.

```quote
Therefore, in the untied model, at every timestep, the only row that is updated in the input embedding is the row $U_{i_{t}}$ representing the current input word. This means that vectors representing rare words are updated only a small number of times. The output embedding updates every row at each timestep. [...] In tied NNLMs, we set $U=V=S$. The update for each row in $S$ is the sum of the updates obtained for the two roles of S as both an input and output embedding.
```

> [!notation]
> - $\mathbf{Em}$ — the embedding matrix, one row per token of the vocabulary.
> - $\mathbf{Ot}$ — the output classifier matrix of an untied model, one row per token.
> - $h$ — the state the output layer reads.

## Method

The source writes the gradient of the negative log-likelihood with respect to each row of the two matrices at one timestep of a language model trained by stochastic gradient descent, taking the current input word and the target word to differ, and reads off which rows move. It checks the reading against the trained models: it computes the cosine distance between every pair of words in the input embedding, in the output embedding and in the tied embedding of a trained small and large model, and reports the Spearman correlation of these three vectors of distances. The correlations are for the word2vec model and for the small and large language models of Zaremba et al. (2014); the recurrent highway network is not in the table.

## Remarks

- The update rules are one step of stochastic gradient descent on the cross-entropy loss of the output, with the input word and the target word distinct, and the claim that they explain the trained embedding is a correlation of the two, not a proof.
- The same analysis in the word2vec skip-gram model, where the state that is read out is the identity, gives the opposite conclusion: the source says tying is not appropriate there, because if the model gives the input word little probability then so is the norm of its embedding — an argument it takes from Goldberg and Levy (2014) — and it notes that the argument does not hold for recurrent models, since the LSTM layers decouple the two ends. [[In a tied word2vec skip-gram model the embedding is the weakest of the three]] is that case measured.
- The argument is about how often a row is updated, which is a statement about the frequency of the words the row stands for: the source reads it as the reason that in the untied model the vectors of rare words are updated only a small number of times, while tying makes every row take the update of the output role at every step and the input role's on top of it.