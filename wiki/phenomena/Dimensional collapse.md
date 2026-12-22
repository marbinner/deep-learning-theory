---
type: phenomenon
summary: "Representations that occupy only a low-dimensional subspace of the space available."
home:
  - "[[Feature learning]]"
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> In contrastive self-supervised learning, the embedding vectors of a trained model can span only a lower-dimensional subspace of the available embedding space, even though the loss prevents the complete collapse in which all vectors are equal.

**Dimensional collapse** is the name [[hua2021decorrelation]] gave to the reachable collapse pattern in which the embedding vectors of a self-supervised model occupy only a lower-dimensional subspace of the space available, as distinct from complete collapse in which all vectors are equal. [[jing2022dimensional]] showed that it also happens in contrastive learning, although the negative examples in the loss are meant to keep every direction in use, and gave two mechanisms for it: the augmentation itself, when it adds more variance than the data along some direction, and the implicit regularization of over-parametrized linear networks, which reaches low-rank solutions even with weak augmentation. Both mechanisms are proved in linear toy models; in trained networks the phenomenon is an observation. Methods without negative examples show it too. For self-distillation with an idealized predictor, [[arbel2026peira]] proves a third mechanism: representations that hold only some of the available directions are stable end points of training.

## The phenomenon

The embedding vectors of a contrastively trained model can span a subspace smaller than the space they live in. The observation, in SimCLR with a two-layer MLP projector trained on ImageNet for 100 epochs, is a covariance spectrum with a number of singular values that drop to zero:

![[Dimensional collapse occurs in SimCLR embeddings on ImageNet]]

The embedding dimension was $128$, and the spectrum was plotted on a logarithmic scale ([[jing2022dimensional]], Figure 2). The same paper reports the collapse in the representation space of a SimCLR model without a projector, of dimension $2048$ ([[jing2022dimensional]], Figure 7). The term is [[hua2021decorrelation]]'s: they observed the pattern in a ResNet-18 baseline on CIFAR-10 with a two-dimensional projector to which a batch-normalization layer had been added, where the projection space collapsed to a single line, and named it dimensional collapse (Section 3.2 of their paper).

In [[Non-contrastive self-supervised learning]] by self-distillation, where a network predicts its own embedding of another view and the gradient is stopped at the target, the collapse can be strong:

![[Self-distillation of a ResNet-18 on CIFAR-10 ends with a low effective rank at four initialization scales]]

## The smallest model that shows it

Two linear toy models show the phenomenon, one for each mechanism, both trained on the [[InfoNCE loss]] by gradient flow. The first is a single linear layer $W^{(1)}$ embedding the input and its additive-noise augmented view; the second is a product of two linear layers without bias, $W^{(2)} W^{(1)}$. The update matrix of the gradient flow is the difference of a weighted data covariance and a weighted augmentation covariance, [[Lemma 2 of the linear contrastive model]].

![[Lemma 2 of the linear contrastive model]]

The single layer collapses when the augmentation is strong enough: with the update matrix fixed and a negative eigenvalue of it, the weight matrix becomes rank deficient and some of its singular values vanish.

![[Strong augmentation makes the linear contrastive weight matrix singular]]

And so, at the level of the embedding, the embedding covariance becomes low rank.

![[Corollary 1 - strong augmentation makes the embedding covariance low rank]]

The two-layer product collapses even with weak augmentation, by a different route: the two layers align, and then each pair of singular values grows at a rate proportional to itself, so the smallest group stays smallest.

![[Weight matrices of a two-layer linear contrastive model align]]

![[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves]]

![[Dimensional collapse occurs by implicit regularization in an over-parametrized two-layer linear contrastive model]]

## Explanations

For contrastive learning two mechanisms are given, one per model, and neither needs the other. With strong augmentation the collapse is a property of the data and the augmentation: the augmentation covariance exceeds the data covariance along some direction, and the weight matrix loses that direction (Section 4.1 of [[jing2022dimensional]]). The source calls the condition strong augmentation, and [[Strong augmentation in the linear contrastive model]] states it as the assumption.

![[Strong augmentation in the linear contrastive model]]

With small augmentation the mechanism is implicit regularization: nothing in the loss asks for a low-rank embedding, but the dynamics of the over-parametrized product reaches one, and the two layers align along the way ([[jing2022dimensional]], Section 5). The small-augmentation condition, under which the update matrix stays positive definite, is [[Small augmentation in the two-layer contrastive model]].

![[Small augmentation in the two-layer contrastive model]]

The source verifies both mechanisms in toy simulations of the linear models, and reports that more layers and a nonlinearity amplify the collapsing effect, while a single layer shows no collapse without strong augmentation (Appendix C). The source extends its theory to multilayer and nonlinear networks empirically (Appendix C of [[jing2022dimensional]]), not by proof.

Self-distillation has no negative examples, and the mechanism is a different one: several representations are stable, and some of them are low-dimensional. This is proved for arbitrary encoders and a linear predictor that is at its ridge regression optimum at every instant, in continuous time and without sampling noise. The directions in question are the [[Nonlinear canonical correlations of two views|canonical directions]] of the two views, the pairs of functions of one view and of the other that are correlated with each other.

![[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]]

When the embedding has room for every direction, one can be missing for two reasons. Its correlation across the views may be below the threshold that the penalty sets, and then no equilibrium holds it. Or its correlation is large enough but it started too small, and then the penalty shrinks it to zero although an equilibrium that holds it exists. The first is a property of the data and the penalty, the second of the start. The second was found before in a linear model with isotropic data, where modes that start below a threshold are trapped at zero (Section 3.2 of [[tian2021dynamics]]).

## How robust is it?

The phenomenon depends on the augmentation. In the linear model it needs strong augmentation; with weak augmentation the single layer does not collapse, and only the two-layer product does (Section 5.1 of [[jing2022dimensional]]). The source varies the amplitude of the augmentation in a simulation of the linear model and shows the collapse appear as the amplitude grows (Figure 3).

The projector matters. A SimCLR model without a projector suffers dimensional collapse in its representation space; a model with a projector does not, which the source reads as evidence that the projector is what prevents the collapse there (Section 6.1). The same paper turns this into DirectCLR, a contrastive method with no trainable projector, which applies InfoNCE to a normalized low-rank sub-vector of the representation (equivalent to a fixed low-rank diagonal projector) and outperforms SimCLR with a trainable linear projector on ImageNet (Table 1).

The strength of the collapse grows with over-parametrization. In the linear toy models, adding layers and adding a nonlinearity amplify the effect; a single layer shows no collapse without strong augmentation (Appendix C).

In self-distillation the start matters. In a linear Gaussian experiment with an exact predictor and four directions to learn, the number of directions that are recovered falls from four to none as the standard deviation of the initial weights is lowered from $10^{-2}$ to $10^{-6}$ (Appendix G.11 of [[arbel2026peira]]).

The objective matters too. For the gradient flow of the [[PEIRA objective]], which rests on the same optimal predictor and has no stopped gradient, [[The only stable equilibria of the PEIRA gradient flow are its global minimizers|the only stable end points]] hold as many directions as the penalty and the embedding dimension allow. The penalty still removes the directions that are weakly correlated across the views.

For contrastive learning the robustness of the collapse in real networks is not measured by either source: [[hua2021decorrelation]] sweeps benchmarks but varies the architecture and the normalization, and [[jing2022dimensional]] studies one model on ImageNet, so how often and how strongly trained networks dimensionally collapse is open.

## What is not understood

The theorems on contrastive learning are about linear toy models with gradient flow, and the source does not prove that the mechanisms carry to the nonlinear networks where the phenomenon is observed. The extension to more layers and a nonlinearity is empirical (Appendix C of [[jing2022dimensional]]), not a theorem. What a real network does when its two adjacent layers are no longer square or its loss is no longer InfoNCE is not derived.

How much of the collapse in a trained network comes from the augmentation and how much from the implicit regularization is not separated: the two mechanisms are proved in different models. The source does not measure the spectrum of a trained network as a function of the augmentation amplitude or the number of layers; it varies those only in its toy models.

For self-distillation the theorem names the stable representations and not how often each is reached. It has no rate, no noise and no finite steps, its predictor is exact, and its target is not a moving average. Which directions a trained network loses, and whether the joint law of the two views predicts them, is the open problem [[Partial collapse in self-supervised learning]].

The relation to downstream performance is one-directional in the sources. [[hua2021decorrelation]] show that removing the collapse, by decorrelated batch normalization, improves linear-evaluation accuracy on CIFAR-10, and [[jing2022dimensional]] show that a low-rank projector improves ImageNet linear probes.

## See also

- [[Low-rank bias]], for the tendency of trained weight matrices and representations to occupy few directions.
- [[Neural collapse]], for the collapse of last-layer features onto class structure late in supervised training.
- [[Spectral bias]], for the order in which a target's frequency components are learned.
