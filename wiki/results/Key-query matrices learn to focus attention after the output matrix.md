---
type: result
summary: In the simplified two-layer transformer, training a key-query matrix changes nothing until the second output matrix has learned the output associations, after which the key-query matrices learn to focus attention on the relevant tokens.
rigor: empirical
provenance: published
source: "[[bietti2023birth]]"
locator: "Section 5 and Figure 3"
assumes: ["[[Bigram data with sequence-specific triggers]]", "[[Simplified two-layer transformer with frozen embeddings]]", "[[Cross-entropy of the next token]]", "[[Stochastic gradient descent with momentum]]"]
shows: ["[[Attention concentration]]"]
about: ["[[Training dynamics of attention]]"]
architectures: ["[[Transformers]]"]
review: draft
---

The source trains the [[simplified two-layer transformer with frozen embeddings]] on [[bigram data with sequence-specific triggers]] with [[cross-entropy of the next token]], minibatch [[stochastic gradient descent with momentum]], batches of 512 sequences of length 256, embedding dimension 128, a fixed learning rate and weight decay. Freezing different layers until iteration 300 and reading memory-recall probes, it finds that training a key-query matrix does not lead to any learning unless the output matrix of the second layer is learned first, and that this output matrix learns the correct output associations when it is trained alone with both key-query matrices at random initialization. Once those associations are learned, the key-query matrices learn to focus attention on the relevant tokens, and the model recovers the induction-head behaviour.

```quote
Figure 3 studies the effect of freezing different layers until iteration 300 on the training dynamics. By looking at memory recall probes, we see that training key-query matrices does not lead to any learning unless $W_{O}^{2}$ is learned first, and that $W_{O}^{2}$ can learn the correct associations even when trained by itself with key-value matrices at random initialization. [...] Then, these associations enable learning key-query matrices that focus the attention on relevant tokens, by storing relevant key-query pairs in the form of associative memories, which eventually recovers the desired induction head behavior and leads to near-perfect accuracy.
```

## Method

Empirical. The source trains the simplified architecture of its Section 4.2: two attention layers with one head each, the query matrices fixed to the identity, and the token, output and positional embeddings, the value and output matrices of the first layer and the value matrix of the second frozen at random initialization; the output matrix of the second layer, the two key-query matrices and a linear feed-forward layer are trained. The experiment of Figure 3 trains on the trigger-output prediction alone, removes the feed-forward layer, and freezes different layers until iteration 300, comparing runs in which each matrix is unfrozen at that point. The memory-recall probe measures, for each stored pair, whether the matrix's largest response is the correct one. The paper also varies the number of triggers and the output distribution (its Section 5 and Appendix E).

## Remarks

- This is an observation on the simplified model and the synthetic data; the paper's informal theorem for the same order of learning is a separate result and is not proved for the finite model it trains.
- The statement is about the order in which the matrices learn and about the attention focusing on the relevant tokens; it does not claim that every key-query matrix becomes sparse, and it says nothing about the entropy of the attention map.
- The probe measures the matrix's associations on the pairs it was designed to store, not the model's accuracy; the paper reports that training the output matrix alone improves the probe but not the predictions.