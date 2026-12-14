---
type: result
summary: For a word that does not occur in the corpus and all other parameters fixed, the row of its embedding that maximises the likelihood has infinite norm when the convex hull of the hidden states does not contain the origin.
rigor: proved
kind: theorem
provenance: published
source: "[[gao2019representation]]"
locator: "Theorem 1 and Theorem 2"
assumes: []
independent-of: [architecture, initialization, algorithm, regime]
review: draft
---

Let $h_1, \dots, h_M$ be the hidden states before the output layer of the $M$ samples of the corpus, none of them the zero vector, and let $r$ be the row of the embedding of a word that occurs in no sample, all other parameters fixed. If there is a vector $u$ with $\langle u, h_i \rangle < 0$ for every $i$, which the source calls a **uniformly negative direction** of the hidden states, then the row that maximises the log-likelihood of the corpus satisfies $\lVert r^\star \rVert = \infty$, and is reached by $r^\star = \lim_{k \to \infty} k u$. The set of uniformly negative directions is convex, and it is not empty exactly when the convex hull of the hidden states does not contain the origin.

```quote
Definition 1 . We say that vector $v$ is a uniformly negative direction of $h_{i}$, $i=1,\cdots,M$, if $\langle v,h_{i}\rangle<0$ for all $i$. [...] Theorem 1 . A. If the set of uniformly negative direction is not empty, it is convex. B. If there exists a $v$ that is a uniformly negative direction of $h_{i}$, $i=1,\cdots,M$, then the optimal solution of Eqn. 2 satisfies $\parallel w_{N}^{*}\parallel=\infty$ and can be achieved by setting $w_{N}^{*}=\lim_{k\rightarrow+\infty}k\cdot v$. [...] Theorem 2 . There exists a $v$ that is a uniformly negative direction of a set of hidden states, if and only if the convex hull of the hidden states does not contain the origin.
```

> [!notation]
> - $M$ — the number of samples of the corpus, one hidden state per sample.
> - $h$ — the hidden state before the output layer; the source writes it `h_i`.
> - $r$ — the row of the embedding of the word that does not occur; the source writes it `w_N`.
> - $u$ — a direction in the same space; the source writes it `v`.
> - $m_{\mathrm{end}}$ — the width of the embedding, which is the width of the state the output layer reads, as in [[Embedding tying]].

## Proof

The source proves it in Appendix A. The log-likelihood of the corpus as a function of the row alone is, up to constants, the mean over the $M$ samples of the negative logarithm of the exponential of the inner product of the state with the row, plus a sum that runs over the other rows and does not depend on the row. Every term is decreasing in that inner product, so along a uniformly negative direction the loss tends to zero and the norm of the row is unbounded. The set of such directions is an intersection of open half-spaces, hence convex. And a vector has a negative inner product with every hidden state exactly when the origin is not in their convex hull, which is the separating hyperplane argument of Theorem 2.

## Remarks

- The theorem is about a word that occurs in no sample of the corpus and about all the other parameters fixed, which is the extreme case of a rare word; a trained model has no such word, and the source does not say what happens to the row of a rare word it has seen.
- The source extends it to rare words in Section 4.2: the loss splits into the part over the samples that do not contain the word, which is convex, and the part that does, and its Theorem 3 bounds how far the optimum of the whole loss is from that of the convex part when the second has small weight and its Hessian is bounded below. The paper adds that for two low-frequency words whose loss pieces overlap the learnt embeddings are then likely to be close to each other, which it reports as observed and does not prove.
- The condition on the hidden states is argued to hold almost surely in practice under layer normalization, in Appendix C of the source, and is not proved for the trained models of its experiments.
- The statement is about the row of the matrix read as the weight of the output layer. In a tied model the same row is also the input vector of the word, so the divergence is a statement about the vector the model uses both to read the word in and to score it, which is what ties the two roles together; in an untied model it is a statement about the output matrix alone, and the input vector of the word is free.