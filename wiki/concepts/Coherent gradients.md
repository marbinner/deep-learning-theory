---
type: concept
summary: "Similar examples have similar gradients, so their sum reinforces shared directions; a measure of this alignment evolves during training and is offered to explain why networks fit common patterns first."
home: "[[Training dynamics]]"
prerequisites: ["[[Gradient descent (definition)]]"]
frameworks: []
models: []
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
explains: ["[[Memorization of random labels]]"]
status: partial
review: draft
---

> [!claim]
> Per-example gradients of similar examples point in similar directions, so their sum is stronger in the directions that benefit many examples at once and the updates of gradient descent are biased towards changes that help many examples rather than one; [[chatterjee2020coherent]] proposes this hypothesis to explain why gradient descent finds common patterns before it memorizes, and [[chatterjee2020making]] defines a scalar [[Gradient coherence|coherence]] of per-example gradients and measures how it changes during training.

**Coherent gradients** is the hypothesis of [[chatterjee2020coherent]] about why gradient descent on a network finds a map that generalizes even when the network is able to fit random labels. Similar examples, or similar parts of examples, have similar gradients; since the overall gradient is the sum of the per-example gradients, the sum is stronger in the directions in which they reinforce each other and weaker in the directions where they disagree. The parameters therefore move faster in the shared directions, so training is biased towards changes that simultaneously benefit many examples. The hypothesis is an explanation of the training dynamics rather than a theorem about every network: the source supports it with heuristic arguments and with experiments that perturb a simple MNIST baseline, and it states that directly verifying the hypothesis is difficult because which examples are similar changes as training proceeds (§1). [[chatterjee2020making]] turns the alignment into a quantity, the [[Gradient coherence|gradient coherence]] $\alpha$, proves its elementary distribution-level properties, and measures its evolution for ResNet-18 and Inception on ImageNet with and without label noise.

```figure
id: coherent-vs-incoherent-gradients
title: Coherent per-example gradients add up; incoherent ones cancel
about: A schematic of coherent gradients. On the left two per-example gradients *g*₁ and *g*₂ point in nearby directions and their sum is long; on the right they point in nearly opposite directions and their sum is short. The inner product in [[Gradient coherence]] measures this alignment.
frame: 0 .. 12 | 0 .. 6
text: (2.6, 5.5) | coherent
arrow: (1, 1) (3.8, 3.2) | *g*₁
arrow: (1, 1) (3.8, 2.4) | *g*₂ | below
arrow: (1, 1) (6.6, 4.6) | sum
text: (10, 5.5) | incoherent
arrow: (8, 2.5) (10.8, 4.7) | *g*₁
arrow: (8, 2.5) (5.4, 0.7) | *g*₂ | below
arrow: (8, 2.5) (8.2, 2.9) | sum | right
```

## Intuition

Take two examples whose gradients each have a shared component and an example-specific component, as in the thought experiment of [[chatterjee2020coherent]] (§1). If the shared components point in the same direction and the example-specific components are orthogonal to each other and to the shared one, the sum of the two gradients carries twice the shared component while the specific components do not reinforce each other. The update is therefore larger in the direction that helps both examples than in either direction that helps only one. With many examples the same counting argument applies to every direction: gradients that agree add constructively, while gradients that disagree cancel, so the overall gradient is dominated by the directions of agreement.

Label noise makes this visible. Randomly permuting the labels of a fraction of the training examples is likely to make similar examples less similar (§2). The source predicts that the per-example gradients become less aligned, the overall gradient becomes more diffuse, and the loss falls more slowly (§2.2). The source also predicts a split between pristine and corrupt examples: the pristine examples still agree with one another, so they should be learned faster than the corrupt ones, and their rate should fall as their number falls (§2.2). This is the mechanism by which coherent gradients is offered as an explanation for the contrast between fitting real data and [[Memorization of random labels|memorizing random labels]].

## The smallest model that shows it

The smallest setting of the hypothesis is the two-example thought experiment: examples $1$ and $2$ have gradients $g_1 = g_1' + g_{12}$ and $g_2 = g_2' + g_{12}$, where $g_{12}$ is the direction they share and $\langle g_1', g_2'\rangle = 0$. Their sum is $g_1 + g_2 = g_1' + 2g_{12} + g_2'$, so the shared direction is weighted twice as heavily as either example-specific direction. For $n$ examples with per-example gradients of roughly equal norm, the source argues heuristically that approximately orthogonal gradients give $\lVert g\rVert^2 \approx n \lVert g^\circ\rVert^2$ while approximately identical gradients give $\lVert g\rVert^2 \approx n^2 \lVert g^\circ\rVert^2$, so greater agreement makes the loss decrease faster to first order (§2.2, Equations (1) and (2)).

> [!notation]
> - $g_i$ — the gradient of the loss on training example $i$ in the two-example thought experiment; $g_i'$ is its example-specific component, $g_{12}$ is the component shared by examples $1$ and $2$, $g$ is the sum of the per-example gradients, and $g^\circ$ is their common norm in the counting argument.

The smallest setting in which alignment is a defined quantity is not a network at all but a probability distribution on vectors. There [[Gradient coherence|gradient coherence]] reduces to a number between $0$ and $1$, equal to $1$ when all vectors agree and to $0$ when their mean is zero ([[Gradient coherence lies between zero and one]]). In a stylized model of mini-batching, averaging $B$ independent draws from that distribution maps coherence $\alpha$ to $B\alpha/(1+(B-1)\alpha)$; for $B>1$, averaging never lowers coherence and strictly raises it unless it is already $0$ or $1$ ([[The coherence of an average of independent gradients is determined by their coherence]], [[Averaging independent gradients never lowers their coherence]]); mixing in zero vectors scales it by the probability of a nonzero vector ([[Zero gradients scale coherence by the fraction of non-zero ones]]). These statements are about distributions of vectors, not yet about the gradients of a trained network.

## Formal statement

The central quantity is the coherence of a distribution of gradients: the expected inner product of two independent draws divided by the expected squared norm of one draw.

![[Gradient coherence]]

Its basic distributional properties, stated in [[chatterjee2020making]] without reference to a model or a learning algorithm:

![[Gradient coherence lies between zero and one]]

![[The coherence of an average of independent gradients is determined by their coherence]]

![[Averaging independent gradients never lowers their coherence]]

![[Zero gradients scale coherence by the fraction of non-zero ones]]

The source writes the distribution as $\mathcal{V}$ and the sample size as `m`; this wiki writes the distribution as $\mathcal{G}$ and the sample size as $n$, and writes the sample coherence as $n\alpha$. The theorems are statements about a probability distribution on vectors in $\mathbb{R}^p$ whose expected squared norm is positive, so they hold whatever the data, target, architecture, initialization, objective, algorithm or training regime; they do not by themselves say that the per-example gradients of a trained network have high coherence or that coherence controls generalization.

## Evidence and limits

The evidence for the coherent gradients hypothesis is perturbative. On MNIST with a one-hidden-layer fully connected network, increasing the fraction of randomly permuted training labels slows training and makes pristine examples learned faster than corrupt ones, and fewer pristine examples reduce their learning rate ([[Label noise slows training and clean examples are learned first]]). This matches the predictions of the hypothesis, but the source describes it as an experiment in support of the hypothesis rather than a proof of it.

The source also turns the idea into a modification of the update: clip the most extreme per-example gradients of each parameter before summing them, so that an update is carried by several examples rather than one. On the same noisy MNIST variants, larger clipping reduces overfitting while also lowering training accuracy, as the hypothesis predicts ([[Winsorized per-example gradients reduce overfitting under label noise]], [[Winsorized stochastic gradient descent]]).

![[Winsorized per-example gradients reduce overfitting under label noise]]

The measurement paper follows the coherence itself during ImageNet training. With real labels, the coherence of ResNet-18 gradients on a fixed sample of $40{,}356$ training examples starts near $10^4$ in epoch 1 and falls towards $1$ as examples are fitted; with all labels randomized it starts between $1$ and $10$, rises steadily to a peak in epochs 40 to 60 between $10^2$ and $10^3$, and then falls again ([[Gradient coherence rises and then falls during ImageNet training]]). Across noise levels the source reports a broad rise and fall, and Inception shows a similar trajectory.

The limits are those the sources state. [[chatterjee2020coherent]] proves no theorem that gradient descent on a network follows coherent gradients; its support is a heuristic counting argument plus experiments on MNIST with a fully connected network, and it notes that a direct verification is difficult because similarity changes during training (§1). [[chatterjee2020making]] proves only facts about distributions of vectors; its experiments observe ResNet-18 and Inception on ImageNet with the architecture, optimizer and schedule it states, without weight decay or data augmentation, and it reports that the increase of coherence during training was unexpected and is not explained by the theory (§5, §6), nor does the theory say where coherence comes from. A further limit is that neither source proves a generalization bound from coherence; the connection to generalization is the interpretation the sources give their experiments.

## Relation to other ideas

- [[Simplicity-to-complexity learning order]] is the observation that networks learn simple functions before complex ones and absorb noise later. [[chatterjee2020coherent]] does not claim to explain that order: it writes that results show biases towards linear functions and functions with low descriptive complexity do not posit a causal mechanism, and that it is interesting to consider whether coherent gradients can provide a unified explanation for these observed biases (§4).
- [[Memorization of random labels]] is the capability that motivates the question: a network can fit random labels, so capacity alone does not explain generalization. In the coherent gradients picture, fitting random labels still happens, but without shared directions the gradients are diffuse and the fit takes longer; the measurement paper finds that even with random labels coherence is far above the orthogonal limit $1$ for much of training, which it reads as networks finding shared patterns even when those patterns do not generalize ([[chatterjee2020making]], §1 and §5).
- [[Early stopping]] is one of the empirical observations the hypothesis is offered to explain: stopping before the individual examples are fitted keeps the parameters in the regime where shared directions dominate.
- [[Cumulative coherence]] is also called a coherence, but it is a different quantity: an $\ell_1$ overlap of dictionary atoms used in sparse recovery, with no relation to per-example gradients.
- The two sources are [[chatterjee2020coherent]], which introduces the hypothesis, and [[chatterjee2020making]], which measures the evolution of gradient alignment and proves the distribution-level properties of the metric.
