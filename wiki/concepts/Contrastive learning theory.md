---
type: concept
summary: "Why pulling augmented views together and pushing others apart yields features that are useful downstream."
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A contrastive loss makes the representations of two augmented views of the same input agree and those of different inputs disagree, and in linear toy models this loss drives the embedding to a low-rank subspace; what the representation is worth downstream is not decided by the loss value alone but by the function class and the training algorithm, and the mechanisms that produce the representation are only proved in linear models and one deep generative model.

**Contrastive learning theory** is the study of what the contrastive objective of self-supervised representation learning does to the representation it trains: which features the loss selects, which directions of the embedding space survive, and whether the representation transfers to a downstream task. It is a theory of failure as much as of success. [[jing2022dimensional]] showed that contrastive learning suffers [[Dimensional collapse]] — the embedding vectors span a lower-dimensional subspace than the space available — and gave two mechanisms, in linear models proved by gradient flow: strong augmentation, and the implicit regularization of an over-parametrized product of two layers. [[saunshi2022understanding]] showed that a contrastive loss alone cannot guarantee downstream performance at all: when the augmentation distributions of different inputs do not overlap, some minimizer of the loss has downstream error near chance, so any guarantee that reads the loss value alone is vacuous in that regime. [[tian2021understanding]] proved, for a dual deep ReLU network, that every layer is updated by a positive semi-definite covariance operator of the augmentation-averaged connection, and that under a hierarchical latent tree model this amplifies the initially lucky units into ones that correlate with the latent variables. [[balestriero2022]] identified VICReg, SimCLR and BarlowTwins with spectral embedding methods and computed their optimal representations in closed form, which shows what rank each loss forces the representation to have. What carries from these models to the SimCLR models that are trained in practice is, with one exception, empirical.

## Intuition

The loss asks that two augmented views of the same input embed close together and that views of different inputs embed apart. What it cannot ask is which property of the input makes the views similar: the loss is indifferent between a representation that codes the semantic content of the image and one that codes its identity, which the augmentation leaves almost untouched. [[saunshi2022understanding]] measured how untouched it is: a classifier trained to recover the input image from one of its standard augmentations reaches over 99.5% accuracy (Section 5.2 of that paper), so the augmentation distributions of different inputs are close to disjoint, and in that regime a representation can separate every augmented point of every input — a low contrastive loss — while carrying no information about the downstream class (Lemma 4.1 of the same paper). The loss does not see the difference, because both representations have the same loss value.

What decides which representation is reached is, then, everything the loss does not say: the function class, the training algorithm, the initialization. [[tian2021understanding]] gave the one piece of the dynamics that is proved for a deep network: the update of every layer is a positive semi-definite covariance operator, so the directions in which the network's weights already vary across data points — and only those that survive averaging over the augmentation — are amplified. Features that the augmentation scrambles away cannot be amplified; features that survive it are amplified in proportion to how much they vary. Which features survive is a property of the augmentation, and the augmentation is where the semantics of the downstream task enter the theory.

The same indifference shows up at the level of the representation's shape. [[jing2022dimensional]] found that trained SimCLR embeddings dimensionally collapse: a number of singular values of the embedding covariance drop to zero. In their linear models the collapse has two causes — the augmentation can add more variance along some direction than the data does, or the dynamics of an over-parametrized product of two linear layers can reach a low-rank solution on its own — and neither cause is a defect of the loss: the low-rank solution is what the dynamics selects.

## The smallest model that shows it

The smallest model in which the loss can be solved exactly is a single linear layer. A [[Linear contrastive embedding model|linear contrastive embedding model]] embeds an input $x \in \mathbb{R}^d$ and its additive-noise augmented view $x'$ by one layer $W^{(1)}$, and is trained on the [[InfoNCE loss]] by gradient flow. Its gradient flow has a closed form: the weight matrix evolves as $\frac{\mathrm{d}}{\mathrm{d}t} W = W M$, where $M$ is a difference of a weighted data covariance and a weighted augmentation covariance.

![[Lemma 2 of the linear contrastive model]]

Both mechanisms of [[Dimensional collapse]] live in this one model. When the augmentation is [[Strong augmentation in the linear contrastive model|strong]] — the augmentation covariance exceeds the data covariance along some direction, so $M$ has a negative eigenvalue — the weight matrix loses that direction:

![[Strong augmentation makes the linear contrastive weight matrix singular]]

and the [[Embedding covariance|embedding covariance]] becomes low rank:

![[Corollary 1 - strong augmentation makes the embedding covariance low rank]]

With [[Small augmentation in the two-layer contrastive model|small augmentation]] the single layer does not collapse, but a [[Two-layer linear contrastive embedding model|two-layer linear contrastive model]] does, by implicit regularization: the two layers align, and each pair of singular values then grows at a rate proportional to itself, so the smallest group stays smallest and the product becomes low rank.

![[Weight matrices of a two-layer linear contrastive model align]]

![[Singular values of a two-layer linear contrastive model evolve at rates proportional to themselves]]

![[Dimensional collapse occurs by implicit regularization in an over-parametrized two-layer linear contrastive model]]

The smallest model that shows what the dynamics does in a *deep* network is the dual network of [[tian2021understanding]]: a pair of deep ReLU networks with tied weights, one branch per augmented view, trained on a contrastive loss of the two embeddings ([[Dual deep ReLU network trained by a contrastive loss]]). Here too the update is a covariance operator, of the network's own augmentation-averaged connection:

![[Each layer of a dual network trained by a contrastive loss is updated by a covariance operator]]

The operator says which directions grow but not what they grow into; for that the source adds a generative model, a hierarchical latent tree model under which over-parametrization makes lucky units — units whose random initial weights happen to correlate with a latent variable — and the amplification turns those lucky units into units that correlate with the latent variables (Theorems 5 and 6 of [[tian2021understanding]]).

## Formal statement

The formal statements, each with the conditions it holds under, are the notes embedded above and below.

> [!notation]
> - $\bm{G}$ — the relation matrix of the dataset: its $(i,j)$ entry is the similarity of examples $i$ and $j$, as the contrastive loss itself defines it; $K$ in the rank formulas below is the dimension of the representation.

What the theory establishes, in order of how close it comes to a trained network:

- In linear models trained by gradient flow, the loss has a closed-form dynamics, and the collapse is proved: the update matrix is a difference of covariances (Lemma 2 of [[jing2022dimensional]]), strong augmentation makes the weight matrix singular (Theorem 1), and an over-parametrized product of two layers becomes low rank by implicit regularization (Theorems 2 and 3, Corollary 2).
- In a dual deep ReLU network, the update of every layer is by a positive semi-definite covariance operator (Theorem 3 of [[tian2021understanding]]), with no assumption on the data; the extension to which features are learned needs a hierarchical latent tree model and over-parametrization (Theorems 5 and 6 of the same paper), and the proof is for the simple contrastive loss, with the [[Triplet loss|triplet]] loss in its soft form and the InfoNCE loss handled for a single negative pair by a residue term the source expects to shrink without proving that it does (Theorem 4).
- The value of the contrastive loss does not determine downstream performance: with [[Disjoint augmentation distributions|disjoint augmentations]] some minimizer of the loss has downstream error near chance (Lemma 4.1 of [[saunshi2022understanding]]), and any transfer bound that reads the loss alone is vacuous in that regime (Corollary 4.1). A guarantee that depends on the function class of the representation is possible (Theorem 4.5 of the same paper), and the source's experiments show the architecture and the algorithm change what is reached on CIFAR-10 and on text (Sections 3 and 5).
- The optimal representations of the standard losses are in closed form and have known rank: a global minimizer of the SimCLR loss is the top singular vectors of the relation matrix, of rank $\min(K, \operatorname{rank}(\bm{G}))$ where $K$ is the representation dimension and $\bm{G}$ the relation matrix (Theorem 5 of [[balestriero2022]]); VICReg can stay full rank (Theorem 1); and a linear probe solves a downstream task exactly if and only if the target lies in the span of the top left singular vectors of $\bm{G}$ (Theorems 8 and 9).

What is *not* established: none of the dynamics theorems applies to a trained network. The collapse is observed in one SimCLR model on ImageNet,

![[Dimensional collapse occurs in SimCLR embeddings on ImageNet]]

and the extension of the linear mechanisms to deeper and nonlinear networks is empirical in every source (Appendix C of [[jing2022dimensional]]; the experiments of Sections 6 and 7 of [[tian2021understanding]]; the Figures 5 and 6 of [[balestriero2022]], where gradient descent does reach the optimum).

## Evidence and limits

The evidence is of three kinds, and it is worth keeping them apart.

**Proved, in models.** The linear-model results are exact: the gradient flow of the InfoNCE loss on one or two linear layers is solved, and the collapse follows. The dual-network covariance operator is proved for arbitrary data and augmentation distributions, at every layer of an arbitrarily deep ReLU network, in the large-batch limit. The lower bound of [[saunshi2022understanding]] is proved for a finite input set with a uniform distribution, a balanced labeling, a representation dimension of $O(n/\log n)$, and disjoint augmentations, and its construction — shuffling the identities of the examples of a representation — is exact. The closed forms of [[balestriero2022]] are about the global optima of the losses on a fixed dataset, not about training dynamics.

**Observed, in trained models.** Dimensional collapse is observed in SimCLR embeddings on ImageNet (one model, one dataset, a $128$-dimensional embedding, Figure 2 of [[jing2022dimensional]]); the same paper reports it in the representation space of SimCLR without a projector, of dimension $2048$ (Figure 7). The latent-tree amplification is observed in deep ReLU networks trained with SimCLR on data generated from a hierarchical latent tree model, by the normalized correlation between the latents and the nodes of the same layer (Tables 4 and 6 of [[tian2021understanding]]). The rank of the learned representation matches the rank of the relation matrix in the experiments of [[balestriero2022]] (Figures 8 and 9). None of these is a survey: how often trained networks dimensionally collapse, and how much of the collapse comes from the augmentation and how much from the implicit regularization, is not measured anywhere.

**Limits of the models.** The linear models are trained by gradient flow, not by the stochastic gradient descent with momentum that real pipelines use, and the two mechanisms are proved in different models: nothing separates their contributions in a trained network. The dual-network theorem says which directions grow, not what the grown weights compute; the feature-emergence part needs the latent tree model, which is a generative model of the data, not a property of real images. The disjoint-augmentation lower bound is about the existence of a bad minimizer: it says nothing about which minimizer an algorithm reaches, and the source's own experiments show that ResNet-18, ViT and MLP-Mixer behave very differently on the same augmentations and the same loss (Section 5.1 of [[saunshi2022understanding]]). The closed forms of [[balestriero2022]] rank the losses' optima, not the trained models, and their downstream analysis is a linear probe on the training data.

The one direction the sources agree on is that the augmentation carries the semantics: it decides which features survive averaging (the covariance operator), which directions the update matrix penalizes (the linear model), and how much the augmentations overlap (the lower bound). The disagreement is about what follows: [[jing2022dimensional]] read the low-rank solution as a defect to be designed around (DirectCLR), while [[saunshi2022understanding]] read the loss value itself as an unreliable guide.

## Relation to other ideas

- [[Dimensional collapse]] is the phenomenon this page's mechanisms explain; its own page holds the observation and the two mechanisms in one place.
- [[Non-contrastive self-supervised learning]] is the other half of self-supervised representation learning: methods with no negative examples, for which the collapse problem takes a different form.
- The covariance operator of [[tian2021understanding]] is a per-layer, augmentation-averaged, time-varying analogue of the [[Neural tangent kernel]], which is a fixed kernel of the sample space; the source contrasts the two explicitly.
- [[Data augmentation theory]] covers augmentation as approximate invariance and as regularization; the contrastive theory takes the augmentation as given and asks what the loss does to it.
- The low-rank solutions of the two-layer model are one instance of [[Low-rank bias]], the tendency of trained networks to occupy few directions; the implicit-regularization mechanism here is proved, in a contrastive model, where the general phenomenon is observed.
- [[balestriero2022]] ties the contrastive losses to spectral embedding methods — Laplacian Eigenmaps, multidimensional scaling, canonical correlation analysis — which places this theory inside the older theory of manifold learning; the relation matrix $\bm{G}$ of that paper is the graph whose Laplacian the optimal representations are built from.
- What is open: whether the linear mechanisms carry to trained networks is not proved anywhere; how much of the observed collapse comes from each mechanism is not measured; and the transfer guarantees that depend on the function class (Theorem 4.5 of [[saunshi2022understanding]]) have not been turned into bounds that a practitioner can read off a trained model.