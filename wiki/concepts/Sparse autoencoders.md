---
type: concept
summary: Learning an overcomplete dictionary of sparsely active directions from a model's activations, so that each activation is reconstructed from few of them.
aliases: [SAE]
home: "[[Interpretability]]"
prerequisites: ["[[Superposition]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A sparse autoencoder learns an overcomplete dictionary of directions in a model's activation space by reconstructing each activation from a small number of them; in the language models where it has been applied, the directions are more interpretable than the neurons, larger dictionaries split a feature into finer features, and clamping a direction changes the model's behaviour in the way its interpretation says.

A **sparse autoencoder** is a one-hidden-layer network trained to reconstruct the activation vectors of a model from a layer with more hidden units than the vectors have dimensions, under a penalty that keeps few units active at once. Its hidden units are meant to be the model's *features*: the directions in activation space that carry one concept, one token in one context, or one computation. The hope is that a network represents more features than it has dimensions, in near-orthogonal directions, so that a dictionary fitted to the activations can recover them, even though the neurons mix them ([[templeton2024scaling]], Section 1). The method matters because it turns the activations of a model into a list of named directions that can be searched, ablated and clamped.

The idea is not new: it is sparse dictionary learning, applied to the activations of a trained network rather than to images or text ([[gao2024scaling]], Section 7). What is new is the scale. [[templeton2024scaling]] train autoencoders with up to 34 million features on the residual stream of [[Claude 3 Sonnet]], and [[gao2024scaling]] train one with 16 million features on GPT-4 activations. The evidence that the recovered directions are the model's features is empirical and indirect, and the pages [[Evaluating sparse autoencoders]] and [[Feature splitting and absorption]] are about the two places where that evidence is weakest.

## Intuition

A model's activation vector at one token is a point in a space of dimension $d$. If the concepts the model uses are directions in that space, then the activation is a weighted sum of a small number of directions, and the weights say how strongly each concept is present. The model's neurons are a basis of the space, but not necessarily the basis the concepts are written in: a neuron can respond to several unrelated concepts, which is [[Polysemanticity]], and then its activation is a sum of unrelated features. A sparse autoencoder looks for a second basis, with more directions than the space has dimensions, in which each activation is a sum of few directions. That is exactly the picture of [[Superposition]]: if a model represents $m > d$ features, their directions cannot all be orthogonal, and each activation uses only the few that are present, so the interference between the directions is small.

The two properties the decomposition needs are therefore *overcompleteness* and *sparsity*. Overcompleteness lets the dictionary have more directions than the space has dimensions; sparsity makes the code that selects them unique enough to be found. Without sparsity the problem has no preferred answer: any rotation of a complete orthogonal basis reconstructs the data as well, and an overcomplete dictionary has many representations of the same vector. With it, the answer is the dictionary under which the typical activation needs the fewest directions, which is the problem of sparse dictionary learning.

The penalty is what makes the code sparse. The original form adds the sum of the feature activations, multiplied by a coefficient $\lambda$, to the reconstruction error; a larger $\lambda$ buys a sparser code at the cost of a worse reconstruction. [[gao2024scaling]] replace it with a TopK activation that keeps the $k$ largest activations and sets the rest to zero, which fixes the number of active features per token and avoids the way the L1 penalty shrinks every activation towards zero (Section 2.3). Either way, the trade-off between sparsity and reconstruction is the central knob, and the page [[Evaluating sparse autoencoders]] is about how to measure what it buys.

## The smallest model that shows it

The smallest setting in which the idea can be seen is one activation vector and a dictionary with one direction more than the vector has dimensions. Take $d = 2$ and three unit directions

$$v_1 = (1, 0), \qquad v_2 = (0, 1), \qquad v_3 = \frac{1}{\sqrt 2}(1, 1),$$

and the activation $x = (1, 1)$ with decoder bias $b^{(2)} = 0$. The activation has two sparse representations in this dictionary: one uses the first two directions, with $z_1 = z_2 = 1$ and $z_3 = 0$, and the other uses the third alone, with $z_1 = z_2 = 0$ and $z_3 = \sqrt 2$. Both reconstruct $x$ exactly, since $v_1 + v_2 = \sqrt 2 \, v_3$. The first has $\lVert z \rVert_1 = 2$ and the second $\lVert z \rVert_1 = \sqrt 2$, so for any $\lambda > 0$ the penalty prefers the second: the sparsest code in this dictionary represents $x$ with one direction, not with the two that a reader would call its true features. The sparse representation is not unique either: any two of the three directions span the plane, so the dictionary of three contains three bases.

This is the geometry that the training rule of the next section acts on, not a fact about trained models. The sources' dictionaries are learned from data by gradient descent, and nothing in the example says which directions a trained autoencoder will find; the example shows only that when directions are not orthogonal, the sparsest code need not be the code in the directions a reader would name, which is the difficulty that [[Feature splitting and absorption]] is about.

## Formal statement

The object is defined once, in [[Sparse autoencoder]]. It is an autoencoder with $m > d$ latents, a ReLU encoder and a linear decoder, trained on activation vectors to minimize the reconstruction error plus a penalty on the feature activations.

![[Sparse autoencoder]]

The definition fixes the architecture and the reconstruction objective; the sparsity penalty is what varies between the two training rules in use. The L1 penalty of [[templeton2024scaling]] adds a coefficient $\lambda$ times the sum of the feature activations, and the TopK activation of [[gao2024scaling]] keeps the $k$ largest latents and zeroes the rest, which removes the need to tune $\lambda$. At a fixed number of latents the second has the better reconstruction-sparsity trade-off, and at a fixed sparsity its scaling law is steeper than the ReLU one.

![[A k-sparse autoencoder reconstructs better than an L1-penalized one at the same sparsity]]

The k-sparse autoencoders of [[gao2024scaling]] are initialized in a way that, with an auxiliary loss, keeps the fraction of dead latents low.

![[Tied initialization of a sparse autoencoder]]

The quantity that the reconstruction is judged by is the normalized reconstruction error, the mean squared error of the reconstruction divided by the error of always predicting the mean activation.

![[Normalized reconstruction error]]

For autoencoders of this kind trained on the residual stream of GPT-4, that error follows a joint power law in the number of latents and the number of active latents.

![[Reconstruction error of a sparse autoencoder follows a power law in its size and sparsity]]

The law is a fit to the autoencoders the source trained, and the source says that it holds only while $k$ is small compared with the dimension of the activation. It is not a theorem about all dictionaries, and the source does not give a mechanism for the exponents. What it does say is that the reconstruction improves smoothly with the dictionary size and the sparsity, so that a larger dictionary is a better reconstruction of the same activations at the same number of active features.

## Evidence and limits

The evidence for the features themselves is empirical and comes in three kinds: comparisons with the neurons, the geometry of the dictionary as its size grows, and interventions on single features.

The first is the comparison that motivates the method. In the residual stream of a small language model, the dictionary directions are more interpretable than the neuron basis, random directions, PCA and ICA, and patching fewer dictionary features than PCA components reaches a given divergence from the target output on indirect object identification.

![[Sparse autoencoders recover more interpretable features than the neuron basis]]

The same comparison holds at production scale, in [[Claude 3 Sonnet]], where a random selection of features is more interpretable and more specific than a random selection of neurons.

![[Sparse autoencoder features are more interpretable than neurons]]

The second is the geometry. As the dictionary grows, a feature of a small dictionary becomes several finer features of a larger one, close in direction and narrower in meaning.

![[A larger sparse autoencoder splits a feature into finer features]]

The third is the intervention. Clamping a feature to a high or a low value changes the model's behaviour in the way its interpretation says, which is the evidence that the direction is used by the model and not only a description of its data.

![[Sparse autoencoder features steer the model they were trained on]]

The safety case for the method rests on the same intervention: some of the features found in a production model respond to deception, sycophancy, bias and dangerous content, and clamping them changes the model's output accordingly.

![[Sparse autoencoders find safety-relevant features in a production language model]]

These are observations in the models and layers that were studied, and the method's limits are as important as its findings. The reconstruction is never exact, and how much of the model's computation a dictionary captures is measured by proxies.

![[Larger sparse autoencoders score better on measures of feature quality]]

The dictionary is also incomplete. [[templeton2024scaling]] report that the 34M autoencoder has about 12 million alive features and still finds features for only about 60% of the London boroughs that the model can name, and both sources report dead features, which they define as latents that do not activate over a sample of ten million tokens. Which concepts get a feature is tied to their frequency in the text, so that a dictionary of a given size covers the common concepts and misses the rare ones.

![[The dictionary size at which a sparse autoencoder finds a concept tracks the frequency of the concept]]

The two sources are also about a small number of models: GPT-2 small and GPT-4 in one, [[Claude 3 Sonnet]] in the other. [[Claude 3 Sonnet]] is proprietary, neither paper reports the text on which the autoencoders are trained, and the second does not report the size of the model.

A further limit is conceptual. The directions are found by reconstructing activations, so they need not be the directions the model's computation uses. [[templeton2024scaling]] say that they lack a rigorous method for deciding whether a feature faithfully captures the model's computation, and caution that the mere existence of a feature that responds to deception should not update a reader's view of how dangerous the model is (Section 6). The interventions are what connect a direction to behaviour, and they are run on a small number of chosen features, not on the whole dictionary. [[Evaluating sparse autoencoders]] is about how far the available measures close this gap.

## Relation to other ideas

The method is the practical form of [[Sparse dictionary learning]]: the dictionary is learned from the activations, and the sparse code is found by the autoencoder's encoder rather than by an iterative algorithm. Its premise is [[Superposition]], and its output is a candidate basis for the [[Linear representation hypothesis]]: if features are directions, a sparse autoencoder is a way to find them without knowing in advance which concepts to look for. [[Polysemanticity]] is what it is meant to undo, and [[Computation in superposition]] is what the directions have to support if the model is to compute with them.

Its relation to the neuron basis is the empirical question of the evidence above, and its relation to other decompositions is a matter of what is reconstructed: [[Transcoders and crosscoders]] replace a layer's computation, or share a dictionary across layers or models, rather than reconstructing one layer's activations. [[Attribution graphs]] and [[Automated circuit discovery]] use the directions as the units of a circuit analysis, and [[Parameter decomposition]] works on the weights instead of the activations.

What is open is whether the features are the right units, and how to tell. The dictionary size at which a feature appears is tied to the frequency of its concept in the text, as [[The dictionary size at which a sparse autoencoder finds a concept tracks the frequency of the concept]] states; [[templeton2024scaling]] say that they lack a rigorous method for deciding whether a feature faithfully captures the model’s computation. The measures of [[Evaluating sparse autoencoders]] capture different things and none of them settles the question, and [[Feature splitting and absorption]] is about the cases where a larger dictionary hides a feature inside a more specific one. Until one of these is settled, the evidence for sparse autoencoders is that they find directions which are interpretable and causal in the models and layers where they have been tried, not that they recover a model's features in general.