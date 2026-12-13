---
type: concept
summary: "The hypothesis that features and circuits recur in models trained from different initializations and data, the measurements of how far they do, and the difference between weak and strong universality."
home: "[[Interpretability]]"
prerequisites: ["[[Circuits and mechanistic interpretability]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
explains: []
architectures: ["[[Transformers]]", "[[Multilayer perceptron]]"]
status: partial
review: draft
---

> [!claim]
> A few percent of the neurons of a GPT-2 model have a counterpart in models trained from other random seeds, and small networks trained on the same algorithmic task implement the same algorithm; whether the same features and circuits recur in models trained on different data and with different architectures is the open part of the universality hypothesis.

**Universality in interpretability** is the hypothesis that the features a network learns — directions in activation space that stand for properties of the input — and the circuits that connect them are not specific to one trained model, but form again across models and tasks, including on different data and with different architectures ([[olahzoom]]). It matters because mechanistic interpretability is expensive and local: if mechanisms recur, a circuit reverse-engineered in one model says something about the next, and a catalogue of features and circuits can be built; if they do not, every model has to be understood on its own ([[gurnee2024universal]], Section 1; [[chughtai2023toy]], Section 7). The evidence comes from two directions. Measurements correlate the activations of individual neurons across models trained from different random seeds and count how many have a counterpart in the others ([[gurnee2024universal]]). Reverse-engineering goes the other way: it exhibits the algorithm a small network implements and asks whether other networks implement the same one ([[chughtai2023toy]]). Both find recurrence, and both find its limits.

## Intuition

Two networks trained on the same task from different random initializations face the same problem, and the hypothesis is that they tend to find the same solution. The first layer of a vision network trained on natural images learns Gabor filters, which the source of the hypothesis calls a widely accepted fact, and the question is whether the same kind of recurrence continues in later layers and in the circuits that connect them ([[olahzoom]], Section "Claim 3: Universality"). The hypothesis is attractive because it would make interpretability cumulative: the source imagines a "periodic table of visual features" that is observed and catalogued across models ([[olahzoom]], Section "Claim 3: Universality").

There is a reason to doubt that the recurrence is exact. A task can have many valid implementations, and which one a network reaches can depend on its initialization. In the networks of [[chughtai2023toy]], every model implements the same algorithm, but the particular features it uses differ from seed to seed, and the paper says that when there are multiple valid solutions the model chooses between them somewhat arbitrarily, even when the training data and the architecture are identical ([[chughtai2023toy]], Sections 1 and 6). The hypothesis therefore has at least two forms, which the paper separates: [[strong universality of a mechanism]], in which the same features and circuits arise in all models trained in similar ways, and [[weak universality of a mechanism]], in which the principles are shared but each model implements them in its own way ([[chughtai2023toy]], Section 1).

The word also covers several levels of description. The universality can be computational, if two networks produce the same outputs; algorithmic, if they use the same sequence of computational steps; representational, if their activations carry the same information; or of implementation, if the same individual components implement the same specialized computations ([[gurnee2024universal]], Section 3.1). The measurements below are of implementation universality in the neuron basis.

## The smallest model that shows it

The smallest setting in which the features and circuits can be read off the weights is group composition. The [[group composition task]] asks a network to read an ordered pair of elements of a finite group and output their product. [[chughtai2023toy]] constructs an algorithm for it, group composition via representations (GCR), and reverse-engineers small MLPs and transformers trained on it. In the GCR algorithm the two inputs are mapped to matrices of an irreducible representation of the group, the matrices are multiplied, and each candidate answer is scored by the character of the product with the inverse of the candidate; a faithful representation makes the correct answer the unique maximum. The paper finds the terms of this algorithm in the weights and activations of every model it trains, across seven groups and two architectures, and supports the reading with ablations that keep or remove the terms the algorithm names ([[chughtai2023toy]], Sections 4 to 6).

The question of universality then has a definite answer in this setting: do different models choose the same representations? They do not ([[chughtai2023toy]], Section 6).

![[Group-composition networks share an algorithm but learn different representations]]

The result is the cleanest form of the distinction. All the models share the algorithm, so the family of circuits is universal in the weak sense, but which irreducible representations a model learns, how many it learns and the order in which it learns them vary across seeds; the six-dimensional representation of the symmetric group on five letters is never learned in the paper’s 50-seed MLP experiment, and a four-dimensional representation that performs better at a fixed weight norm is learned less often than another of the same dimension ([[chughtai2023toy]], Section 6 and Figure 7). The paper concludes that interpreting one network is not enough to understand behaviour across networks, and holds out the hope of a catalogue of universal features for real tasks ([[chughtai2023toy]], Section 7).

## Formal statement

The hypothesis itself is stated as a conjecture, not a theorem. It claims that analogous features and circuits — not identical ones — form across models and tasks.

![[Analogous features and circuits form across models]]

To test the conjecture one needs a measure of how universal a component is. The measure used for individual neurons is the [[excess correlation]]: the correlation of a neuron's activations with the best-matching neuron of every other model, above the correlation with the other model's layer multiplied by a random Gaussian matrix, which serves as a baseline for a layer without a privileged neuron basis.

![[Excess correlation]]

With that measure, the number of universal neurons in GPT-2 can be counted ([[gurnee2024universal]], Section 4.1). The models compared are five seeds each of GPT-2 small, GPT-2 medium and Pythia-160M, and the activations are computed over 100 million tokens of the Pile test set.

![[One to five percent of GPT-2 neurons are universal across random initializations]]

The paper does not sample the neuron basis: it interprets the neurons above the threshold, groups them into a few families, and reports that these replicate many findings that earlier, single-model work had described ([[gurnee2024universal]], Section 4.3).

![[The universal neurons of GPT-2 fall into a few interpretable families]]

The two results say different things about the hypothesis. The first bounds how much of a model is universal in the component-level sense: between 1 and 5 percent of the neurons, with GPT-2 small the outlier at 4.16 percent. The second says that the universal neurons usually have clear interpretations: their weight statistics — large norm, negative bias, sparse and skewed activations — are the properties the paper would expect of monosemantic neurons ([[gurnee2024universal]], Sections 4.2 and 4.3).

[[gurnee2024universal]] suggests that its measurement could be replicated on an overcomplete dictionary basis that is more likely to contain the true model features (Section 7). [[lan2024quantifying]] measures on such a basis, the features of sparse autoencoders: it pairs them across models of one family — Pythia-70m against Pythia-160m, two pairs of Gemma models, and Llama 3-8B-Instruct against Llama 3.1-8B — by the correlation of their activations, and compares the paired feature spaces with rotation-invariant indexes, each against the scores of randomly paired features. It finds that the paired feature spaces are statistically similar, most of all in middle layers and for semantically matched subspaces such as time, calendar and emotions, but that only $10$ to $30\%$ of the feature pairings survive its filters, and it reads the result as evidence for [[weak universality of a mechanism]] with a notable fraction of features idiosyncratic to particular autoencoders ([[lan2024quantifying]], Sections 4 and 6).

![[Sparse-autoencoder feature spaces are similar across language models of one family]]

The comparison covers language models that share a tokenizer; the conjecture is stated for models and tasks without restriction, so what the measurement shows is one special case of it, and the paper says that models with different tokenizers cannot be compared this way (Limitations).

## Evidence and limits

The evidence for the hypothesis is real but narrow, and each source states its own limits.

- **The models compared share almost everything.** Within each model family, [[gurnee2024universal]] varies only the random seed: the architecture and the data are held fixed, and the paper calls this the smallest change and a bound on what larger changes allow (Section 3.1). It compares five seeds of models of 160 to 410 million parameters, and says that universality across model families is made difficult by tokenization differences (Section 7).
- **The unit is the neuron, not the feature.** The correlation is computed in the neuron basis, and individual neurons are often polysemantic; the paper says that its experiments could be repeated on an overcomplete dictionary basis, which is more likely to contain the true features (Section 7). A few percent of universal neurons is therefore a statement about one basis, not a count of universal features.
- **The fraction is not monotone in scale.** GPT-2 small has 4.16 percent universal neurons against 1.23 percent in GPT-2 medium and 1.26 percent in Pythia-160M, and the paper leaves open whether the fraction falls with model size, since it has no larger models trained from several random seeds (Section 6.3).
- **The vision evidence is anecdotal.** The source of the hypothesis says that the only evidence it can offer is anecdotal: a couple of low-level features, such as curve detectors and high-low frequency detectors, seem to form across AlexNet, InceptionV1, InceptionV3 and residual networks and in models trained on Places365, and it says that further work is needed to know whether the universality of some low-level vision features is the exception or the rule ([[olahzoom]], Section "Claim 3: Universality").
- **The algorithmic evidence is synthetic.** The group-composition result covers seven finite groups and two small architectures, all on a task whose algorithm the authors construct; the paper says that it does not test whether the conclusions carry to larger models that perform practical tasks ([[chughtai2023toy]], Section 7).
- **Earlier measurements disagreed.** The related work of [[gurnee2024universal]] reports that studies of representational similarity in vision found that networks with different initializations can exhibit very low similarity and need not converge to a unique basis, while others found that networks learn the same low-dimensional subspaces but not identical basis vectors, or can be linearly stitched together with little loss (Section 2). The neuron-level measurement above is a different measurement from those: it compares the neuron basis across seeds within a model family, not the representational similarity of whole networks.

The GPT-2 measurement of [[gurnee2024universal]] compares seeds within a model family, so in each comparison the architecture and the data are fixed; the group-composition measurement of [[chughtai2023toy]] varies the architecture across a family of synthetic group-composition tasks; and the vision observations of Olah et al., which do range over architectures and data, are, in the authors’ own word, anecdotal ([[olahzoom]], Section "Claim 3: Universality"). The hypothesis that analogous features and circuits form across models and tasks is therefore still a conjecture, and the sources above give it support in the settings they can measure without establishing its scope.

## Relation to other ideas

Universality is a claim about mechanisms, and it is stated in the frame of the [[linear representation hypothesis]], that concepts are directions in activation space: a feature that recurs in another model is a direction that carries the same property there, and the measurements above compare the activations of neurons rather than the directions themselves. It is also constrained by [[superposition]] and [[polysemanticity]]: if a network stores more features than it has dimensions, one neuron can stand for several unrelated features, and two models may represent the same feature in different bases, so neuron-level universality can undercount feature-level universality ([[gurnee2024universal]], Sections 4.2 and 7). The paper proposes repeating its experiment on an overcomplete dictionary basis, such as that of [[sparse autoencoders]], which is more likely to contain the true features ([[gurnee2024universal]], Section 7).

The [[Platonic representation hypothesis]] asks whether models trained on different data and modalities converge to a shared representation of the reality that generates the data. Universality in interpretability asks whether the same features and circuits can be found in different models.

Whether a circuit found in one model can be expected in another is what the hypothesis decides, and with it whether [[circuits and mechanistic interpretability]] can accumulate results across models. If the hypothesis is true in the strong form, a circuit found in one model transfers to the next. The group-composition paper concludes that reverse-engineering one network is not enough to understand behaviour across networks, and holds out the hope that a catalogue of universal features may exist for real tasks ([[chughtai2023toy]], Sections 6 and 7).