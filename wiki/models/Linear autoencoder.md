---
type: model
aliases: [Linear autoencoders, LAE]
summary: "A two-layer linear network trained to reconstruct its input, which learns the principal subspace, and with an L2 penalty on its two layers, the principal directions themselves."
home: "[[Model systems]]"
prerequisites: ["[[Linear regression]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A two-layer linear network trained to reconstruct its input minimizes the reconstruction error at the orthogonal projection of the data onto its top principal subspace, and the loss cannot tell the basis of that subspace apart; with an L2 penalty on the two layers the symmetry group of the loss is reduced to the orthogonal group, the encoder becomes the transpose of the decoder, and the decoder's left singular vectors are the principal directions themselves, so — in the words of [[kunin2019landscapes]] — "we can perform PCA by training a regularized LAE and computing SVD of the decoder".

The **linear autoencoder** is a feed-forward network with a bottleneck: an encoder maps each input to a few latent coordinates, a decoder maps them back, and the only training signal is that the reconstruction should be close to the input. [[plaut2018principal]] describe a feed-forward autoencoder with a bottleneck as "a simple autoencoder that implements dimensionality reduction"; the linear autoencoder is that model with linear activations, and the training target of every example is the example itself, so no label is needed. With linear activations and a squared error, the reconstruction error depends on the two layers only through their product and the optimal product is the one that orthogonally projects the data onto its top principal subspace ([[kunin2019landscapes]], Section 1, invoking the Eckart–Young theorem; [[plaut2018principal]], Section II-G, reporting Bourlard & Kamp 1988 and Baldi & Hornik 1989). The critical points of the three regularized losses are known in closed form: they form smooth manifolds that [[kunin2019landscapes]] parameterize explicitly (their Theorem 4.2). [[plaut2018principal]] proposed to recover the loading vectors from the weights of a trained autoencoder, a proposal Plaut stated as a hypothesis whose earlier proof was erroneous, and [[kunin2019landscapes]] prove that the L2-regularized autoencoder does learn the principal directions as the left singular vectors of the decoder (their abstract), attributing the recovery seen in Plaut's experiments to the L2 regularization used in training (their Section 1).

## Definition

![[Linear autoencoder (definition)]]

Two linear layers, encoder and decoder, of widths $d$ and $m$, with the identity activation and no biases on mean-centered data. The training target of every example is the example itself, so no label is needed; the bottleneck $m$ is the number of latent coordinates the representation keeps. The model is a [[Two-layer linear network (definition)|two-layer linear network]] fitted to reconstruct its own input, and the general form of fitting a matrix through a product of factors is [[Matrix factorization (definition)|matrix factorization]]. In this model the target of the fit is the input matrix itself, so the optimal product is the one that orthogonally projects the data onto its top principal subspace, and the solution is written by the [[singular value decomposition (definition)|singular value decomposition]] of the data ([[kunin2019landscapes]], Section 1).

Biases may be included: at the optimal bias parameters the loss of a linear autoencoder with biases equals the loss of the bias-free autoencoder on the mean-centered data ([[kunin2019landscapes]], Appendix A; [[plaut2018principal]], Section II-G). The statements below are on the bias-free form.

## Why theory uses it

- **The loss has a closed form.** The reconstruction error of the product $W^{(2)} W^{(1)}$ is minimized at the best rank-$m$ approximation of the data, so the optimum is the truncated singular value expansion of $X$ ([[The reconstruction loss of a linear autoencoder is minimized by the orthogonal projection onto the top principal subspace]]). Nothing has to be simulated to know what the model computes at its best.
- **The symmetry is exact and visible.** Without a penalty the loss is invariant under every invertible linear map of the bottleneck, $(W^{(1)}, W^{(2)}) \mapsto (G W^{(1)}, W^{(2)} G^{-1})$, so the minima form a smooth manifold and the latent basis is not identified by the loss at all ([[kunin2019landscapes]], Section 1): the learned latent representation is only defined up to deformation by invertible linear maps.
- **The regularized landscape is fully characterized.** With an L2 penalty on the two layers, [[kunin2019landscapes]] prove that every critical point has the encoder transposed to the decoder ([[A linear autoencoder with L2 regularization has transposed encoder and decoder at every critical point]]), that the critical points form a smooth submanifold parameterized by index sets of principal directions and orthogonal frames, and that near any critical point each loss is a standard degenerate saddle (their Theorems 2.1, 4.2 and 4.4). The source presents this as a unified characterization of the loss landscapes of linear autoencoders with and without regularization (its Section 7).
- **The minima are a maximum a posteriori estimate, and the source relates them to probabilistic PCA.** The minima of the regularized loss are the maximum a posteriori estimate of the model with a Gaussian prior on the two layers, and at the matched noise level the critical points of the rescaled loss are those of probabilistic PCA ([[The minima of an L2-regularized linear autoencoder are the maximum a posteriori estimate of its own Bayesian model]]). The source reads the penalty strength as the noise variance of probabilistic PCA: directions of the data below it are collapsed to zero.

## What it reproduces

### The principal subspace, and nothing more

At every global minimum of the unregularized reconstruction loss, the product of the two layers is the orthogonal projection of the data onto the span of its top $m$ principal directions, and the loss depends on the two layers only through their product, so the minimum is attained on a whole manifold of pairs of layers.

![[The reconstruction loss of a linear autoencoder is minimized by the orthogonal projection onto the top principal subspace]]

This is the classical fact that [[plaut2018principal]] state as background, attributing it to Bourlard & Kamp (1988) and Baldi & Hornik (1989), and that [[kunin2019landscapes]] restate through the Eckart–Young theorem. The minimizer is not unique: every invertible linear map of the bottleneck gives another minimum, so the trained weights span the principal subspace but do not identify the principal directions; the bottleneck coordinates are correlated and not sorted by variance, and the solutions for different bottleneck sizes are not nested ([[plaut2018principal]], Section II-G). Plaut's proposal to recover the directions by taking the left singular vectors of the trained decoder was stated as a hypothesis whose earlier proof was erroneous, and [[kunin2019landscapes]] attribute the recovery seen in his experiments to the $L_2$ regularization used in training (their Section 1).

### The regularized model learns the directions

At every critical point of the sum-penalized loss the encoder is the transpose of the decoder.

![[A linear autoencoder with L2 regularization has transposed encoder and decoder at every critical point]]

At the minima, the left singular vectors of the decoder are the principal directions of the data whose squared singular values are above the penalty, up to sign, each compressed by the factor $(1 - \lambda\, s_i^{-2})^{1/2}$.

![[The decoder of an L2-regularized linear autoencoder has the principal directions as its left singular vectors]]

The source draws this conclusion itself: "Hence we can perform PCA by training a regularized LAE and computing SVD of the decoder" ([[kunin2019landscapes]], Section 6.1). The source checks the claim empirically: on synthetic data trained with Adam only the sum loss pulls the encoder and the transposed decoder together, while both the product and the sum losses recover the left singular vectors of the data from the trained product (Section 5.1); on the MNIST test set only the sum-loss decoder has left singular vectors matching the principal directions up to sign (Appendix D.1, Figure 7).

The minima are also the maximum a posteriori estimate of the model with a Gaussian prior on the two layers, and at the matched noise level the critical points of the rescaled loss coincide with those of probabilistic PCA.

![[The minima of an L2-regularized linear autoencoder are the maximum a posteriori estimate of its own Bayesian model]]

The correspondence is of critical points, not of generative models: the source notes that the two models differ and gives the scalar example. Directions of the data whose squared singular value falls below $\lambda$ are collapsed to zero no matter how many samples there are; the source states this and the comparison it makes with probabilistic PCA, where the same happens to eigenvalues dominated by the noise variance ([[kunin2019landscapes]], Section 3).

### Under which conditions

| Part of the setup | Condition | Statements under it |
| --- | --- | --- |
| data | [[Mean-centered data with distinct nonzero singular values]] | [[The reconstruction loss of a linear autoencoder is minimized by the orthogonal projection onto the top principal subspace]] (proved), [[A linear autoencoder with L2 regularization has transposed encoder and decoder at every critical point]] (proved), [[The decoder of an L2-regularized linear autoencoder has the principal directions as its left singular vectors]] (proved), [[The minima of an L2-regularized linear autoencoder are the maximum a posteriori estimate of its own Bayesian model]] (proved) |
| architecture | [[Linear autoencoder (definition)]] | all four statements (proved) |
| objective | [[L2 regularization (definition)]] | the three regularized statements (proved); the projection statement holds without any penalty |

## What it leaves out

- **The latent basis is not identified without a penalty.** The unregularized loss cannot tell the principal directions apart from any other basis of the principal subspace, so a statement about "the" representation a trained autoencoder learns is not available for it; the statements above are about the product of the layers and about the regularized model. What an optimizer reaches from a given initialization on the unregularized loss is a question about the algorithm, and the source's landscape theorems answer it only for the three losses it studies.
- **The theorems assume distinct singular values.** Every statement above assumes that the data are mean-centered and have distinct nonzero singular values, which holds with probability one for a sample from a continuous distribution; what happens with repeated singular values the sources do not say, and the best low-rank approximation is not unique when they repeat ([[The best rank-k approximation of a matrix is its truncated singular value decomposition]]). The sum-loss results additionally need the penalty strength distinct from every squared singular value ([[kunin2019landscapes]], Theorem 4.2 and its footnote).
- **The statements are about the loss, not about a run.** They characterize the minima and the critical points; that an optimizer reaches one of them is a separate question, which the source's curvature theorem addresses only for gradient descent with a small enough learning rate, and whose experiments are of single training runs on MNIST and synthetic data ([[plaut2018principal]]'s runs used Adam with weight decay; [[kunin2019landscapes]]' on Adam).
- **It is a linear model.** The source's theorems are about linear autoencoders: it applies elementary linear algebra "to completely resolve dynamics in the special case of LAEs" (Section 1.1), and presents its results as a unified characterization of the loss landscapes of LAEs with and without regularization (Section 7). Nothing here says what a non-linear or deeper network computes.
- **The connection to probabilistic PCA is at a matched noise level.** The correspondence of critical points needs the penalty set to the noise variance of probabilistic PCA, and the generative models differ; the source does not claim that training the autoencoder is maximum a posteriori estimation of probabilistic PCA in general, only at the matched setting.

## See also

- [[Linear autoencoder (definition)]] for the model, and [[Matrix factorization]] for the general form of fitting a matrix through a product of factors.
- [[Singular value decomposition]] for the factorization that writes the solution, and [[The best rank-k approximation of a matrix is its truncated singular value decomposition]] for the Eckart–Young theorem the projection statement rests on.
- [[Implicit bias in matrix factorization]] for the question of which solution an optimizer selects among the minima, which the unregularized autoencoder leaves open.