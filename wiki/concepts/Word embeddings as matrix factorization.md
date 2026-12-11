---
type: concept
summary: "Word-embedding objectives are matrix factorizations: skip-gram with negative sampling reproduces a shifted pointwise mutual information matrix, and GloVe fits the logarithm of the co-occurrence counts."
home: "[[Feature learning]]"
prerequisites: ["[[Singular value decomposition]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Two word-embedding methods in common use are matrix factorizations in disguise: at the optimum of skip-gram with negative sampling, the inner product of a word vector and a context vector is the pointwise mutual information of the pair minus the logarithm of the number of negative samples, and GloVe fits the logarithm of the co-occurrence counts by a product of two vectors and two biases.

**Word embeddings as matrix factorization** is the view that a method which learns dense vectors for words is, at its optimum, a way of factorizing a matrix of word-context statistics. The idea it replaces is older than the embeddings: a count-based method builds a matrix whose rows are words and whose columns are contexts, and reduces it to a few dimensions by [[Singular value decomposition]], on the argument that words in similar contexts have similar meanings. The embedding methods train on pairs instead of on the matrix, and they were presented as a different kind of model. [[Levy and Goldberg (2014)]] showed that the difference is one of weighting and of what is left out, not of what is optimized: the objective of skip-gram with negative sampling is maximized when the matrix of inner products is the matrix of pointwise mutual information, shifted by a constant.

The page is about what the objectives optimize and what the resulting matrix is. It is not about how good the embeddings are on a task: the optimum of an objective and the vectors that a training run returns are different objects, and the source finds that for some tasks there is a large discrepancy between optimizing the objective and doing well on the linguistic task (Section 5 of [[Levy and Goldberg (2014)]]).

## Intuition

A corpus is summarized by counts: how often each word and each context occur together, and how often each occurs at all.

![[Word-context co-occurrence data]]

The count matrix is large and sparse, and most of its cells are zero. A count-based method replaces it by a matrix of association scores, the pointwise mutual information being the standard one, and then keeps the few directions in which it varies most. An embedding method instead asks a binary question of every pair, whether it came from the corpus or from a random draw, and fits the vectors so that the answer is as accurate as possible.

The two are the same question. A classifier that separates observed pairs from random ones learns, for each pair, the log-odds that the pair is observed. Those odds compare the probability of the pair under the corpus with the probability of the same pair under independence, which is the ratio whose logarithm is the pointwise mutual information. The positive term rewards a high inner product on the observed pairs and the negative term rewards a low inner product on the randomly drawn ones, so the inner product is pinned at the value at which the two balance (Section 3.1 of [[Levy and Goldberg (2014)]]).

What the balance point is can be read off the two forces. For a pair, the positive term grows with the count of the pair, and the negative term grows with the product of the two marginal counts, because that is how often the pair would occur if the two words were independent. The inner product settles where the ratio of the two forces equals the ratio of the counts, and the logarithm of that ratio is the pointwise mutual information (Section 3.1 of [[Levy and Goldberg (2014)]]).

## The smallest model that shows it

Take a vocabulary of two words and a corpus of $100$ pairs in which the word $a$ occurs $50$ times, the context $z$ occurs $20$ times, and the pair $(a,z)$ occurs $20$ times. The pointwise mutual information of the pair is $\log(20 \cdot 100 / (50 \cdot 20)) = \log 2$, about $0.69$. Train skip-gram with negative sampling with one negative sample per pair.

![[Skip-gram with negative sampling objective]]

For this pair the objective is $20 \log \varsigma(x) + 10 \log \varsigma(-x)$, where $x = u_a^\top v_z$ and the second coefficient is the expected number of negative draws, $\kappa n_a n_z / n = 1 \cdot 50 \cdot 20 / 100 = 10$. Its derivative with respect to $x$ is $20\,\varsigma(-x) - 10\,\varsigma(x)$, which vanishes when $\varsigma(x) = 2/3$, that is at $x = \log 2$. The inner product settles at the pointwise mutual information, and with $\kappa$ negative samples the same calculation puts it at the pointwise mutual information minus $\log \kappa$.

The example works because the two words can be given vectors whose product is anything: the pair is optimized on its own. That is what the dimension condition of the general statement buys, and it is the part of the statement that fails when the embedding is smaller than the matrix.

## Formal statement

The matrix that the objective is factorizing is the pointwise mutual information of the counts, shifted by the logarithm of the number of negative samples.

![[Pointwise mutual information]]

![[Shifted pointwise mutual information matrix]]

The characterization of the optimum is exact when every cell of the matrix can be set independently, which needs as many dimensions as the matrix has rank.

![[Embedding dimension at least the rank of the shifted pointwise mutual information matrix]]

Under that condition the objective separates into one term per pair, and the optimum of each term is a computation.

![[The optimum of skip-gram with negative sampling is the shifted pointwise mutual information matrix]]

The explicit side of the same picture is GloVe, which fits the logarithm of the counts directly instead of a matrix built from them.

![[GloVe objective]]

The bias terms are what makes the two sides agree: the marginal probability of a word enters the logarithm of the count as a term that depends on that word alone, and a bias can absorb it, so that the inner product carries the association of the pair. The same algebra appears in the derivation of the model, where the exchange symmetry of words and contexts is restored by adding the two biases.

The matrix of pointwise mutual information is not arbitrary: under a generative model of the corpus it is the inner product of latent vectors of low dimension. That is the other direction of the correspondence, and it explains why a low-rank factorization can fit it at all.

![[Random-walk discourse model]]

![[Pointwise mutual information is the inner product of the word vectors in the random-walk discourse model]]

## Evidence and limits

The theorem about the optimum is proved, and what it does not say is as important as what it says. It characterizes the maximum of the objective, not the vectors that a training run returns: the source states that it is not aware of a formal proof that the stochastic gradient updates it uses maximize the dot product of similar words (Section 2 of [[Levy and Goldberg (2014)]]), and the statement therefore leaves the algorithm out. The paper does measure how far a representation is from the optimum in the value of the objective: it evaluates the objective at each method's representation and reports the percentage deviation from the optimal value, 7.4% for the representation that skip-gram with negative sampling returns at $r = 1000$ and $\kappa = 1$ (Section 5.1, Table 1).

The dimension condition is where the correspondence becomes an approximation. When the embedding is smaller than the rank of the matrix, the inner products cannot all take their optimal values, and the objective becomes a weighted approximation: the loss of a pair grows with its count, so frequent pairs are fitted more closely than rare ones (Section 3.2 of [[Levy and Goldberg (2014)]]). Truncated SVD minimizes an unweighted error instead, and the source measures how far each method is from the optimal value of the objective: shifted positive PMI comes within a fraction of a percent, SVD is further away and becomes much worse as the number of negative samples grows (Table 1 of the same paper). The source conjectures that this weighting is why its SVD representation lags behind the trained one on analogy questions (Sections 1 and 5.2).

The matrix itself is awkward as an object. Pairs that were never observed have pointwise mutual information minus infinity, so the matrix is dense and not finite; the source replaces it by the positive part, which is sparse, and reports that the positive part comes close to the optimum of the objective (Section 3.3 and Table 1 of [[Levy and Goldberg (2014)]]). The positive part is a different matrix, and the theorem is about the one with the negative entries.

The GloVe side is a model, not a theorem. The log-bilinear form is derived from desiderata on the ratio of co-occurrence probabilities, and the weighting function and its exponent are chosen by experiment (Section 3 of [[Pennington et al. (2014)]]). What the derivation establishes is that a model of that form has the symmetries the ratios require, not that the objective's optimum is the log co-occurrence matrix.

The generative side is an approximation. The theorem of [[arora2016latent]] is about the latent vectors of the model, and its authors say that the error of the pointwise mutual information relation could be comparable to the leading term, and that they find a higher error for that relation empirically (Remarks 1 after Theorem 2.2 of that paper). The source derives a training objective from the theorem and checks its predictions on trained vectors, which is evidence for the model and not a proof about the optimizer.

How the representations compare with each other is a separate question, and it has been measured. [[Levy et al. (2015)]] put the positive PMI matrix, its truncated SVD, skip-gram with negative sampling and GloVe under one notation and made the hyperparameters of each method explicit, so that the same choices can be made for all four (Section 3 of that paper). The paper reports the comparisons on word similarity and analogy datasets trained on English Wikipedia, with a 500-dimensional representation for the three factorization methods (Section 4.2).

## Relation to other ideas

The correspondence puts word embeddings in the same family as the other factorizations of a matrix. [[Low-rank bias]] is the phenomenon that trained matrices have a small effective rank; here the rank is a property of the target rather than an outcome of training: the paper reports that a PMI matrix is closely approximated by a low-rank one (Section 1 of [[arora2016latent]]), and under its model the matrix of pointwise mutual information is the inner product of $r$-dimensional vectors up to the error of Theorem 2.2.

Which factorization of that matrix a run reaches is the subject of [[Implicit bias in matrix factorization]]. The optimum of the objective is fixed by the theorem, but when the dimension is smaller than the rank there are many factorizations at the same loss, and the algorithm and the initialization choose among them. The source's conjecture that the weighting of the objective is what distinguishes the trained vectors from the truncated SVD is a statement of this kind (Section 5.2 of [[Levy and Goldberg (2014)]]).

The quantity at the centre of the correspondence also appears in the theory of contrastive learning. A contrastive learner trained on co-occurrence is minimized by representing the [[Pointwise mutual information kernel]] of its co-occurrence distribution, which is the pointwise mutual information of a pair of observations under that distribution, obtained from the log-odds ratio of the contrastive objective (Section 4.2 of [[huh2024platonic]]). [[Contrastive learning theory]] is where the dynamics of that approximation are studied.

The [[Linear representation hypothesis]] takes the next step and reads the directions of the embedding space as the content of the representation. The factorization view says what the space is fitted to; it does not say that a direction has a meaning, which is a separate claim.

The view also has a boundary. It says nothing about contextual embeddings, whose vectors depend on the sentence rather than on the word, and it is a statement about the objective of a method rather than about the representations that a trained model uses internally.
