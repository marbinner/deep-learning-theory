---
type: concept
summary: "Removing weights before training, and what decides which subnetworks train."
home: "[[Optimization]]"
prerequisites: ["[[Overparameterization]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Pruning at initialization chooses which weights to remove from a network before it is trained. On the vision networks where it has been measured, the subnetworks it finds fall below pruning after training in accuracy, and their masks can be replaced by a random choice at the same per-layer fractions without loss.

**Pruning at initialization** removes a chosen fraction of a network's weights before any training, using only the network at its initialization and, in some methods, a mini-batch of data, and then trains the remaining subnetwork. It matters because the alternative, training the dense network and pruning it afterwards, pays the whole cost of training a model that is then thrown away; a mask found before training would save that cost ([[frankle2021pruning]], Section 1; [[wang2020picking]], Section 1). The question is the one the lottery ticket hypothesis poses, whether a sparse subnetwork can train to the accuracy of its dense parent from the parent's initialization, but the lottery ticket procedure finds its subnetworks by training the dense network many times ([[frankle2019lottery]]).

The question this page is about is what decides which subnetworks train. The scores that pruning methods compute at initialization are heuristics for which weights will matter after training. The evidence below is that these heuristics find the right *fraction* of weights to keep in each layer but not the right weights, and that the layerwise proportions are the useful information they extract ([[frankle2021pruning]]).

## Intuition

A network that is much wider than its task needs can lose most of its weights and still train ([[frankle2019lottery]], Section 1). The lottery ticket experiments show that a sparse subnetwork of a small vision network, reset to its parent's initialization, can match the parent's accuracy ([[frankle2019lottery]]). The natural next step is to find such a subnetwork without training the parent, by scoring each weight at initialization and keeping the highest scores.

Two things make that step hard.

The first is that the loss at initialization is not informative in the way it is after training. [[wang2020picking|Wang et al.]] put it directly: at initialization the loss is no better than chance, so a criterion that preserves the loss preserves a quantity that has not yet become meaningful. Their alternative is to preserve the gradient norm, which controls how fast training can reduce the loss ([[wang2020picking]], Section 4).

The second is a conservation law. For a large class of gradient-based scores, the total score of the weights into a hidden unit equals the total score of the weights out of it, at every initialization and every step of training ([[tanaka2020pruning]], Theorem 1). Summed over a layer, the law says that the total score of each layer is the same, so the *average* score of a layer is inversely proportional to the number of weights in it. Global pruning keeps the highest scores, so it removes the weights of the largest layer first. At a high enough sparsity it empties that layer, and the network can no longer be trained; the source calls this layer collapse ([[tanaka2020pruning]], Section 4).

The conservation law explains why the first single-shot methods fail at extreme sparsity, and it also says what to do about it: score the weights again after each pruning step, so that a layer that has become smaller receives higher scores in the next round, and use a score that is positive and conservative. That is the design of SynFlow, which needs no data and reaches the maximal compression without emptying a layer ([[tanaka2020pruning]], Sections 5 and 6).

## The smallest model that shows it

The smallest setting in which the conservation law can be seen is a fully connected network with two layers and a homogeneous activation, $f(x) = W^{(2)} \varphi(W^{(1)} x)$, with no biases. Let $\mathcal{R}$ be a scalar function of the output, and let $\zeta$ be its [[Synaptic saliency]]. The neuron-wise law says that, for each unit $i$ of the hidden layer, the total saliency of the weights into the unit equals the total saliency of the weights out of it ([[tanaka2020pruning]], Theorem 1). Summing over the $m_1$ hidden units gives the same total for the two layers. The first layer has $m_1 d$ weights and the second has $m_1$ output weights, so the average saliency of the first layer is smaller by the factor $d$ when the two totals are equal. A global rule that keeps the weights with the highest saliency therefore prunes the first layer, the larger one, at a higher rate than the second ([[tanaka2020pruning]], Section 4).

The calculation shows why the failure is structural rather than a defect of one score: any score in the conserved class has the same bias toward the largest layer. It also shows why iteration helps. Once the first layer has lost weights, its remaining weights are fewer, its total score is spread over fewer entries, and its average score rises relative to the second layer, so the next round prunes it less ([[tanaka2020pruning]], Section 5).

This is a calculation about a two-layer network; the empirical results below are about ResNet and VGG networks on image classification, and the two are not the same setting. Appendix A of the comparison lists the networks, datasets and training of its experiments.

## Formal statement

The procedure is a definition. It fixes no scoring rule; the score is what distinguishes one method from another.

![[Pruning at initialization (definition)]]

The first score used for pruning at initialization is the connection sensitivity of SNIP, the normalized magnitude of the change in the loss when a connection is removed ([[lee2019snip]], Section 4.1).

![[Connection sensitivity]]

GraSP replaces the loss with the gradient norm ([[wang2020picking]], Section 4), and SynFlow uses a score that is positive and data-free ([[tanaka2020pruning]], Section 6). Of the three, SynFlow's score is a member of the class of synaptic saliencies of scalar functions of the network's output; SNIP's score, the absolute value of a member of the class normalized over the connections, and the GraSP score, the source says, are closely related to that class rather than instances of it ([[tanaka2020pruning]], Section 4).

![[Synaptic saliency]]

The conservation law that the class obeys is the next statement. It holds for a feed-forward network whose activation is continuous and homogeneous, at every initialization and every step of training ([[tanaka2020pruning]], Theorem 1).

![[Neuron-wise conservation of synaptic saliency]]

## Evidence and limits

The central evidence is a comparison of four methods at initialization on the same networks. SNIP, GraSP, SynFlow and magnitude pruning all surpass random pruning at some sparsities, and all of them fall below magnitude pruning after training ([[frankle2021pruning]], Sections 4 and 7).

![[Pruning at initialization falls below magnitude pruning after training]]

The comparison says that the early methods are worse; the ablations say what information the methods use. If the identity of the pruned weights does not matter, then the methods are choosing a per-layer fraction and no more, which is the reading the source gives its own experiment ([[frankle2021pruning]], Section 5).

![[Masks found at initialization are insensitive to shuffling and reinitialization]]

The one method that avoids the layer collapse of the conserved scores is SynFlow, which iterates and uses a positive, data-free score ([[tanaka2020pruning]], Sections 6 and 7).

![[Iterative synaptic flow pruning reaches higher accuracy than SNIP and GraSP at high compression]]

What the theory covers is narrower than what the experiments cover. The conservation law is a theorem about feed-forward networks with homogeneous activations ([[tanaka2020pruning]], Theorem 1); the experiments are image classification with ResNet and VGG networks, and the paper's own guarantee about maximal compression is a theorem about a class of iterative scoring algorithms, not about the trained accuracy of the subnetworks ([[tanaka2020pruning]], Theorem 3).

A different line of theory asks whether a random network contains a good subnetwork at all, without asking whether it trains. The answer is yes, in a precise sense: a sufficiently wide random ReLU network contains a weight-subnetwork that approximates any bounded target network, with no training ([[malach2020proving]], Theorem 2.1).

![[A random network contains a weight-subnetwork that approximates a bounded target network]]

That result is an existence statement about expressive power. It does not say that an efficient algorithm finds the subnetwork, and it does not say that the subnetwork trains from its initialization; the source shows that finding an optimal weight-subnetwork is computationally hard in the worst case ([[malach2020proving]], Section 2.1). The existence theorem is about which functions a random network contains; the comparison above is about which weights the scores find at initialization, and the page keeps the two questions apart.

The limits of the evidence are the limits of the experiments.

- **Small networks and image classification.** The ablations cover ResNet-20, VGG-16, ResNet-18 and ResNet-50 on CIFAR-10, [[Tiny ImageNet]] and ImageNet ([[frankle2021pruning]], Appendix A). The statements above record the datasets they can name. The source does not test language models or other modalities.
- **One-shot against iterative.** The benchmark magnitude pruning after training uses one-shot pruning, so that it is compared on equal terms with the early methods, which do not train between pruning steps ([[frankle2021pruning]], Section 3). Iterative variants of SNIP improve on the one-shot version but still collapse a layer before the maximal compression ([[tanaka2020pruning]], Section 7).
- **The cause is not known.** The authors of the comparison do not identify a cause for why the methods are insensitive to the specific weights they prune at initialization, and leave the question open ([[frankle2021pruning]], Section 7).
- **The guarantee is about collapse, not accuracy.** SynFlow provably reaches the maximal compression without emptying a layer, but the theorem does not say that the resulting subnetwork matches the accuracy of the dense network ([[tanaka2020pruning]], Theorem 3 and Section 7).

## Relation to other ideas

Pruning at initialization is the early end of a spectrum whose other end is [[Iterative magnitude pruning]], which trains the network, removes the smallest weights, resets the survivors and repeats. The winning ticket of the lottery ticket hypothesis is the object that the early methods try to find without the training ([[frankle2019lottery]]). The difference is information: iterative pruning sees the network after training, and pruning at initialization sees only the initialization.

The conservation law is a statement about [[Homogeneous networks|homogeneous]] networks, whose output scales as a power of the weights. The source notes that similar conservation properties have been observed in the network-complexity, implicit-regularization and interpretability literature ([[tanaka2020pruning]], Section 4).

The scores are also used after training, where they behave differently: SNIP, SynFlow and magnitude pruning improve and become sensitive to shuffling and reinitialization when they are applied later in training ([[frankle2021pruning]], Section 6). The failure is specific to the initialization, not to the scores.

What pruning at initialization is for is compression, and it is one of the two procedures in [[Pruning and quantization compression]]. The evidence above is about whether it can replace pruning after training; the source of the comparison concludes that it cannot, and that reducing the cost of training by pruning early requires accepting a loss of accuracy ([[frankle2021pruning]], Section 7).
