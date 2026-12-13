---
type: phenomenon
summary: "Whether networks trained separately learn the same representations, how that is measured, and how far the agreement reaches."
home:
  - "[[Feature learning]]"
  - "[[Phenomena]]"
prerequisites: ["[[Singular value decomposition]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Networks of the same architecture trained from different random initializations learn representations that a similarity index can align layer by layer, and some of their units are near-perfect counterparts; the agreement is partial, at the granularity of single units most of all in the middle layers, and how far it reaches across architectures and datasets has been measured but not explained.

**Representational similarity** is the agreement between the representations that two networks compute for the same inputs, measured by a scalar index over the activations of a layer. The question it answers is the one [[li2016convergent]] asked as *convergent learning*: two networks trained from different initializations reach similar accuracy, but do they compute the same features, or different features that happen to work? It matters in practice as well as for theory: [[li2016convergent]] notes that data-parallel training cannot simply average the parameters of its workers, and suggests that solving the correspondence between their units could reduce the synchronization it needs (Section 1). The sources on this page measure it in two ways: agreement between units, which is a statement about individual features, and agreement between layers, which is a statement about the similarity structure of the whole representation. The two are measured differently, and no source computes both for one pair of networks.

## The phenomenon

The measurement is made by choosing an index and a granularity. At the granularity of layers, the index that two of the sources on this page use is the centered kernel alignment of [[kornblith2019similarity]], and its sanity check is the clearest form of the phenomenon: for each layer of one network, the most similar layer of another network of the same architecture, trained from a different initialization, is the layer in the same position.

![[Centered kernel alignment identifies the corresponding layer across initializations]]

The same index shows that the agreement has a shape. It grows with the width of the layers, and the early layers saturate first:

![[Wider networks learn more similar representations across initializations]]

It is not confined to networks of one architecture or one dataset. Early layers agree across two datasets:

![[Early layers learn similar representations on different datasets]]

And the internal structure of the agreement differs between architectures: a transformer keeps its representation similar from its lower to its higher layers, while a ResNet divides it into stages.

![[Vision transformers have a more uniform representation structure than residual networks]]

The same heatmap, taken between two architectures rather than within one, says which layers of one correspond to which layers of the other, and the correspondence is many to one: many more ResNet layers are needed for a few of the lowest transformer layers.

![[The lower layers of a residual network match a small set of the lowest transformer layers]]

At the granularity of units, the phenomenon is the one [[li2016convergent]] reported: align the units of two networks by the correlation of their activations, and the best matches are near-perfect counterparts, while a substantial fraction of units has no counterpart in the other network above a correlation of $0.5$.

![[Some features are relearned across initializations and others are not]]

The two granularities give different pictures, and no source reports both for one pair of networks. [[kornblith2019similarity]] classifies the unit-matching work of Li et al. as neuron alignment rather than layer alignment, and its own index is invariant to a permutation of the units (Section 2.2 and Section 4).

## The smallest model that shows it

The smallest object in which the question can be posed is one layer. Its [[representational similarity matrix]] is the matrix of inner products between the activations on pairs of examples, and it is what the index compares. For a linear layer, $\Psi = XW$, so

$$G = \Psi\Psi^\top = X W W^\top X^\top ,$$

and the matrix depends on the weights only through $W W^\top$: two linear layers whose weight matrices differ by an orthogonal factor have the same representational similarity matrix and the same value of any index built on it. An index of this kind measures the subspace a layer uses and the scale of its directions, and not which orthonormal basis it chooses inside that subspace. This is the argument of [[kornblith2019similarity]] for requiring less invariance: an index that is invariant to a general invertible linear transformation cannot tell two layers of width at least the number of examples apart at all (Section 2 and Theorem 1).

The smallest empirical setting in which the agreement is visible is a single intermediate layer of two networks: the first two principal components of that layer, computed on the CIFAR-10 test set for one network, plot the examples in almost the same arrangement as the first two principal components of the same layer of an architecturally identical network trained from a different initialization ([[kornblith2019similarity]], Figure 1).

![[The large principal components of an intermediate layer agree across initializations]]

That is the whole of the phenomenon in one layer, and it is what the layer-level indexes measure when they compare two whole networks: a whole network is a stack of such layers, and the question becomes which layer of one corresponds to which layer of the other.

## Explanations

What the sources offer is a decomposition of the agreement into parts, each measured.

At the level of units, [[li2016convergent]] finds that the shared structure is a subspace rather than a set of directions: a sparse linear map from one network's layer to the other's predicts units almost as well as a dense one, and the authors read this as units that span low-dimensional subspaces which are common to several networks while the basis vectors inside them are not.

![[A few units of one network predict the units of another]]

They also report that the mean activation values of units, which vary widely within a network, converge to an almost identical distribution across networks ([[li2016convergent]], Section 5).

At the level of layers, [[kornblith2019similarity]] reports that the agreement comes with training: a trained network is much more similar to another trained network than to an untrained one, on the same data or on different data. The paper does not say which part of training produces it.

For the difference between architectures, [[raghu2021vision]] gives a mechanism internal to the model: the skip connections of a transformer carry most of the information from one layer to the next, so a higher layer inherits the representation of a lower one.

![[Skip connections carry most of a transformer's representation]]

What the early layers can see accounts for another part of the difference. A ResNet's lower layers have a fixed and local receptive field, while a transformer's lower layers attend both locally and globally, and the features of the more global heads are measurably different from those of a ResNet's lower layers ([[raghu2021vision]], Section 5).

![[Lower ResNet layers are most similar to the local attention heads of a transformer]]

## How robust is it?

The agreement between initializations of one architecture is the part with the most evidence behind it. [[kornblith2019similarity]] reports it for ten ten-layer convolutional networks on CIFAR-10 and for transformer encoders on a translation task, and [[li2016convergent]] for four AlexNet-derived networks on ImageNet, with correlation and with mutual information as the measure of unit similarity.

The agreement across datasets is weaker and is reported once. Early layers of models trained on CIFAR-10 and CIFAR-100 agree, and much less so for untrained networks ([[kornblith2019similarity]], Section 6.3). The source does not report the same comparison for two datasets whose images differ in kind.

The agreement is also measured in chess, where the seven public models were trained by human imitation, self-play and distillation on different games and come in three architectures ([[litman2026all]], Sections 1 and 2.3) — though several share training data or lineage (Section 6). They have a middle-layer mutual nearest-neighbour alignment score above the raw-board baseline in 20 of the 21 pairs, including pairs that set a convolutional network against a square-token transformer and against a transformer that reads the position as text.

![[Chess model representations converge in middle layers]]

The agreement is not confined to one layer or one pair of initializations: over training, two chess models with different architectures and training data grow increasingly aligned with each other while moving away from their untrained controls ([[litman2026all]], Section 5.5, Figure 8; Appendix Figures A1 and A2).

![[Chess models converge as they increase capability]]

The agreement is not uniform over the depth of a network. At the unit level, [[li2016convergent]] reports the fraction of units with no counterpart above a correlation of $0.5$ rising from 17% in `conv1` to 92% in `conv4` and falling to 75% in `conv5`, so the middle layers are where its networks differ most. At the layer level, [[kornblith2019similarity]] recovers the corresponding layer in 99.3% of the cases on its own networks. The two measurements are of different networks, with different indexes, and neither source compares them.

The comparisons across architectures are repeated on other pairs of models. The lowest 100 layers of a ResNet152 are most similar to the lowest 30 layers of a ViT-H/14, and the lowest 60 layers of a ResNet50 to about the lowest 25 layers of a ViT-B/32 ([[raghu2021vision]], Appendix B).

The index itself is a choice, and the sources treat it as one. [[kornblith2019similarity]] compares CKA with canonical correlation analysis, SVCCA, projection-weighted CCA, linear regression and linear HSIC, and reports that only CKA passes its sanity check on convolutional networks, while all of them pass it on transformer encoders. It leaves open whether kernels other than the linear and RBF kernels would be better, and which weighting of the eigenvector inner products is appropriate.

## What is not understood

Nothing in the sources says why independently trained networks should agree at all. [[li2016convergent]] calls its study an initial investigation and leaves to future work the question of whether regularization or optimization strategies increase or decrease the agreement (Section 6). [[kornblith2019similarity]] shows that the agreement is a property of trained networks rather than of untrained ones but does not derive it from the training dynamics.

How much of the agreement is forced by the data is not measured. The one comparison across datasets is between two datasets of the same kind of images, and no source varies the input distribution while holding the architecture and the training fixed.

The unit-level and layer-level measurements are made on different architectures, datasets and indexes: [[li2016convergent]] measures units of AlexNet-derived networks on ImageNet by correlation, and [[kornblith2019similarity]] measures layers of ten-layer convolutional networks on CIFAR-10 by centered kernel alignment, and neither source computes both for one pair of networks.

The layer-level index summarizes a comparison of two layers into one number, and the sources report structure that the summary does not show. [[kornblith2019similarity]] reports that the subspace on which two networks agree is much lower-dimensional than the activations, about ten dimensions in the penultimate layer of its CIFAR-10 networks, which is the number of classes, and [[raghu2021vision]] names the collapse of a layer comparison into one number as the limitation of its own method.

## See also

- [[Neural collapse]], for the structure that last-layer features take late in supervised training.
- [[Linear representation hypothesis]], for the claim that concepts are encoded as directions in activation space.
- [[Low-rank bias]], for the tendency of trained representations to occupy few directions.
- [[Platonic representation hypothesis]], for the conjecture that models trained on different data and modalities converge to a shared representation.
