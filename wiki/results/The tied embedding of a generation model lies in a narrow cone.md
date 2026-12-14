---
type: result
summary: In a base transformer trained on WMT 2014 English-German with tied embeddings, the word vectors lie in a narrow cone and almost every pair has a positive cosine.
rigor: empirical
provenance: published
source: "[[gao2019representation]]"
locator: "Section 3 and Figure 1"
assumes: ["[[Input embedding tied to the output classifier]]"]
architectures: ["[[Transformers]]"]
unreported: [target, initialization, objective, algorithm, regime]
review: draft
---

In a base transformer trained on the WMT 2014 English-German task to 27.3 BLEU, with the input embedding and the softmax weights of the last layer tied to one matrix, the rank-2 singular value projection of that matrix puts its word vectors close together, in a narrow cone, and the cosine of almost every pair of words is positive. The same projection of a word2vec embedding, and of the softmax parameters of a two-layer convolutional classifier on MNIST, spreads its vectors around the origin.

```quote
We can see from Figure 1(a) that the word embeddings are clustered together and only lying in a narrow cone. Furthermore, we find the cosine similarities between word embeddings are positive for almost all cases.
```

## Method

The source trains the base transformer of Vaswani et al. with its official code and its default hyperparameters on the WMT 2014 English-German dataset, takes the tied embedding matrix of the trained model, projects it to two dimensions by its two largest singular values, and plots it against the same projection of a word2vec embedding and of the rows of the softmax layer of a two-layer convolutional classifier on MNIST. It says it also analyses an LSTM-based model and finds the observations similar; the projection it reports is that of the transformer.

## Remarks

- The measurement is one model on one task, read through a rank-2 projection, and the source gives no number for the aperture of the cone or for the distribution of the cosines.
- The paper reports no model in which the embeddings are untied, so the observation is not a controlled comparison: it does not say what the same model's embedding looks like when the two matrices are separate.
- The source motivates the study by the dual role of the tied matrix, as the input of the first layer and the weights of the last, and explains the effect in Section 4 by the optimization of low-frequency words, whose hidden states vary widely; more than 90 per cent of the words of its corpus have a frequency below $10^{-4}$. The setting of "The row of a word that does not occur in a tied model diverges" is the extreme case of that analysis.
- The paper's remedy, a penalty on the sum of the cosines of every pair of word vectors, raises BLEU by 1.08 on English-German and 0.93 on German-English and flattens the singular value spectrum of the embedding, which the source reads as the regulariser expanding the space of the embeddings; it says it is still unclear whether the method has improved the representation power of the learnt word embeddings.