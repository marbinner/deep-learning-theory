---
type: concept
summary: "Why reconstructing hidden parts of the input yields features that transfer, in models where this can be analysed."
home: "[[Feature learning]]"
prerequisites: ["[[Masked language modelling]]"]
frameworks: []
models: ["[[Linear autoencoder]]", "[[Spiked covariance model]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Training a model to predict the masked parts of its input from the visible parts can select the shared latent structure of the data where unsupervised reconstruction of the full input selects noise or the wrong directions, in several tractable models of self-supervised pretraining.

**Masked prediction theory** is the theoretical study of masked self-supervised pretraining: objectives that hide part of an input and ask a model to reconstruct what is hidden from what remains. It asks which latent structure such a task recovers, under which data distributions and masking schemes, and whether the pretraining loss controls downstream error. The theory is developed separately for deterministic masked autoencoders, linear predictors, sparse coding dictionaries and a discrete patch model, and the answers differ across these settings: masking can force a predictor to align views that share a latent variable, recover a latent factor where PCA fails, or rule out the overfitting of an over-realized dictionary that an unmasked reconstruction loss permits, while on some covariances PCA is still the better linear method. The methods come from the [[Contrastive learning theory]] of spectral decomposition and graph connectivity and from high-dimensional asymptotics of ridge regression and PCA; the objects analysed are tools such as the [[Linear autoencoder]] and the [[Spiked covariance model]].

## Intuition

Unmasked reconstruction has an easy solution: predict the input from itself. In the linear case it is solved by the top principal directions of the data's covariance, which explain variance without distinguishing structure shared across coordinates from structure that is local to one coordinate. Masking removes the trivial solution. To reconstruct a hidden coordinate from the others, a model must use the correlations between the hidden part and the visible part, and correlations that arise from a shared latent variable are exactly what survives when the hidden coordinate is drawn independently of the visible subset. In sparse coding, an unmasked reconstruction loss can be lowered by a larger dictionary that fits measurement noise in the target, while masking the coordinates used for scoring removes that incentive ([[chidambaram2023hiding]]).

The price of masking is a second effect. The visible part of the input is a noisy view of the whole, so the masked task rewards representations that stay close for two views of the same input. That pulls together the representations of inputs whose visible views can share the same masked target view, which in a classification dataset means it can merge views from different classes. The strongest pretraining guarantee therefore bounds the downstream error by terms for the masked loss, the label error, the autoencoding error, and a constant. In the two-class patch model with shared patches, with the shared-patch fraction raised to the number of patch positions below one twelfth, increasing the mask ratio above one half raises the label error and lowers the residual eigenvalues ([[zhang2026theoretical]]).

## The smallest model that shows it

The smallest setting is a linear predictor on a Gaussian-like vector $x \in \mathbb{R}^d$: to predict coordinate $k$ from the other coordinates by ridge regression, with the $k$-th coefficient fixed to zero. The resulting coefficient matrix has zero diagonal, and its error on new data is the quantity compared with PCA in [[wortsman2026random]]. What the comparison shows is that there is no general winner. On an [[Autoregressive Toeplitz covariance]] the local correlations that a zero-diagonal predictor is restricted to use make masked ridge regression beat PCA unless the number of PCA directions is extensive in the dimension:

![[Masked self-supervised ridge regression outperforms PCA on an autoregressive covariance]]

On a single-spike covariance the ordering reverses for every number of directions:

![[PCA outperforms masked self-supervised ridge regression on a spiked covariance]]

A second small model shows what masking can add to reconstruction: a linear masked autoencoder on a [[Heteroskedastic spiked covariance model]], where coordinates have different noise variances and the shared latent direction is weak. Unmasked PCA-like reconstruction follows the largest covariance directions, which in this model are the noisy coordinates; the masked objective must predict a coordinate from the others and is made to align with the latent direction:

![[Masked linear reconstruction recovers a latent direction where PCA fails]]

The smallest sparse model has the same structure: a dictionary whose learned version can have more atoms than the ground-truth dictionary, a signal from a sparse linear combination of atoms, and reconstruction error on all coordinates. An unmasked reconstruction loss can be lowered below the ground-truth loss by a larger learned dictionary that fits noise, while masking the coordinates used for scoring removes that incentive:

![[Over-realized sparse coding with reconstruction loss can fail to recover the ground-truth dictionary]]

![[Masked sparse coding recovers the over-realized dictionary as the signal grows]]

## Formal statement

The formal statements, each with its conditions and its quoted passage from the source, are the notes embedded above and below.

- For masked autoencoders, [[Masked reconstruction loss is lower bounded by alignment loss of mask-induced positive pairs]] turns the reconstruction loss into an alignment loss over views that share a masked target.
- For the spectral form of a masked autoencoder, the downstream classification error of the encoder is bounded by the pretraining loss plus the mask-induced label error, under a bi-Lipschitz decoder: [[Downstream classification error of U-MAE is bounded by its pretraining loss]].
- For the generative question, the encoder of a minimizer recovers the latent variables shared between masked and visible parts under a hierarchical latent-variable model: [[Masked autoencoder recovers the shared latent variables of a hierarchical latent model]].
- For the linear comparison with PCA, [[Masked linear reconstruction recovers a latent direction where PCA fails]] gives recovery and separation under heteroskedastic noise, while [[Masked self-supervised ridge regression outperforms PCA on an autoregressive covariance]] and [[PCA outperforms masked self-supervised ridge regression on a spiked covariance]] compare the two methods on two covariances.
- For sparse dictionaries, [[Over-realized sparse coding with reconstruction loss can fail to recover the ground-truth dictionary]] and [[Masked sparse coding recovers the over-realized dictionary as the signal grows]] contrast the unmasked and masked reconstruction objectives.
- For the choice of mask ratio, [[Mask ratio trades label error against graph connectivity in a two-class patch model]] states the trade-off between label error and residual eigenvalues in the mask-induced augmentation graph.

### Masked autoencoder bounds

![[Masked reconstruction loss is lower bounded by alignment loss of mask-induced positive pairs]]

![[Downstream classification error of U-MAE is bounded by its pretraining loss]]

### Identifiability of latent variables

![[Masked autoencoder recovers the shared latent variables of a hierarchical latent model]]

### Masked versus unmasked linear prediction

![[Masked linear reconstruction recovers a latent direction where PCA fails]]

![[Masked self-supervised ridge regression outperforms PCA on an autoregressive covariance]]

![[PCA outperforms masked self-supervised ridge regression on a spiked covariance]]

### Sparse coding dictionaries

![[Over-realized sparse coding with reconstruction loss can fail to recover the ground-truth dictionary]]

![[Masked sparse coding recovers the over-realized dictionary as the signal grows]]

### The mask-ratio trade-off

![[Mask ratio trades label error against graph connectivity in a two-class patch model]]

## Evidence and limits

The results above are theorems about population objectives or about the global minimizers of explicit losses, not about the training dynamics of finite networks. Their evidence differs by question.

**Bound from the loss to downstream error.** The bounds of [[zhang2022how]] are proved for a masked autoencoder whose decoder admits a pseudo-inverse encoder with bounded autoencoding error, with a bi-Lipschitz decoder and an added uniformity term for the downstream bound. They are about the spectral contrastive loss on the mask-induced augmentation graph, and their constants are not estimated. The same paper measures average intra-class and inter-class patch distances for different mask ratios on CIFAR-10 and interprets them as showing the trade-off between residual eigenvalues and label error in practice (Section 4.2), but the theorem itself is an upper bound with unspecified constants. The mask-ratio theorem of [[zhang2026theoretical]] is a closed-form calculation in a discrete two-class patch model with shared patches; the source's empirical estimate on ImageNet-100 using a VQ-VAE patch graph is consistent with its qualitative prediction (Section 6.3).

**Identifiability from the latent structure.** The identifiability theorem of [[kong2023understanding]] assumes a hierarchical data-generating process with invertible functions and a masked autoencoder whose encoder and decoder are jointly invertible with nonsingular decoder Jacobian. It identifies the shared latent variables of a population minimizer up to a one-to-one mapping; it does not provide an algorithm for finding the mapping and assumes the dimensions of the latent blocks are known.

**Linear comparisons with PCA.** The comparisons of [[wortsman2026random]] are in the infinite-data (population) limit with vanishing ridge penalty for an autoregressive covariance, and in the infinite-data limit for a spiked covariance; the finite-sample comparison is numerical. The recovery theorem of [[medina2026hidden]] holds with high probability above an unspecified sufficient sample complexity, is proved for the exact mask-averaged objective in the proportional limit $n/d \to \alpha$, and does not bound the convergence of any algorithm; the sharper threshold quoted there comes from a heuristic replica calculation. The assumptions on the noise variance law in the heteroskedastic model are needed for the separation from PCA.

**Sparse coding.** The negative result of [[chidambaram2023hiding]] shows that the ground-truth dictionary is not optimal for the unmasked population reconstruction loss once the learned dictionary has sufficiently many columns; it says nothing about what a particular finite-sample algorithm learns. The positive result for masked sparse coding is an asymptotic statement in the high-signal limit and gives no finite-sample rate; the incoherence condition on the restricted dictionary is needed to decode the support of the sparse code from the visible coordinates.

## Relation to other ideas

- [[Contrastive learning theory]] is the parent framework for the spectral analysis of the mask-induced graph: the masked autoencoder loss is bounded by an alignment loss on positive pairs that are defined by complementary masking, and the downstream bound is an instance of the spectral contrastive downstream bound.
- [[Data augmentation theory]] treats augmentation as invariance; masking is a specific augmentation here, and the mask-induced graph is its analogue of the augmentation graph.
- [[Masked language modelling]] is the practical task behind the theory; the bounds above analyse masked autoencoders and linear predictors rather than the transformer objective of masked language modelling.
- [[Linear autoencoder]] and [[Spiked covariance model]] are the models in which the linear masked predictor is compared with PCA; on a single-spike covariance PCA has smaller infinite-data error than SSR ([[wortsman2026random]]), while on the heteroskedastic spiked model masked linear reconstruction recovers the spike where PCA does not ([[medina2026hidden]]).
- [[Non-contrastive self-supervised learning]] is the other large family of self-supervised objectives.
- [[Masked autoencoder]] defines the reconstruction model analysed in the first group of results; [[Masked sparse coding loss]] and [[Sparse coding reconstruction loss]] define the objectives in the sparse coding comparison.
