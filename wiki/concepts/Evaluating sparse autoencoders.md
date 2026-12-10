---
type: concept
summary: "What reconstruction, sparsity and interpretability scores measure, and where they disagree."
home: "[[Interpretability]]"
prerequisites: ["[[Superposition]]", "[[Linear representation hypothesis]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Sparse autoencoders are judged by how faithfully they reconstruct activations at a given sparsity, how interpretable their latents are, and how well they support downstream tasks; in the settings where the scores have been compared, they rank autoencoders differently, and no one of them decides whether an autoencoder is good.

**Evaluating sparse autoencoders** is the problem of deciding which of two dictionaries is better, and the field has not settled it. A [[Sparse autoencoders|sparse autoencoder]] is trained without labels, by reconstructing a model's activations from a sparse combination of learned directions. Reconstruction is cheap to measure, but the papers that introduce the scores say that it is not the goal: the goal is a dictionary whose directions name the features the model uses ([[cunningham2023sparse]]; [[karvonen2025saebench]]). The field has therefore built three families of scores, and they do not always agree.

## Intuition

An autoencoder is a dictionary with an encoder and a decoder. The encoder maps an activation $x$ to a hidden vector $z$ with more entries than $x$ has dimensions, and the decoder maps $z$ back to a reconstruction $\hat x$. The training objective keeps few entries of $z$ nonzero, so each activation is reconstructed from a short list of dictionary directions. This is the [[Sparse dictionary learning|sparse dictionary learning]] problem, applied to the activations of a language model rather than to images or patches ([[cunningham2023sparse]]).

The first family of scores measures **reconstruction at a given sparsity**. Sparsity is measured by the number of active latents, $L_0$: a lower $L_0$ is a higher sparsity. Reconstruction is the mean squared error between $x$ and $\hat x$ or the [[loss recovered]] when the reconstruction replaces the activation in the model's forward pass. The two are put together in the [[sparsity-fidelity frontier]]: for each $L_0$, the best reconstruction error a family of autoencoders reaches. A dictionary that is better on the frontier has a smaller error at the same $L_0$, or a smaller $L_0$ at the same error ([[karvonen2025saebench]]).

The second family measures **interpretability**. The [[automated interpretability score]] has a language model write a description of a latent from the sequences that activate it, and then tests whether the description predicts which held-out sequences activate it. A high score says that the description is a good predictor of the latent's activations. It does not by itself show that the latent is causally used by the model ([[cunningham2023sparse]]). The third family asks instead whether the dictionary is useful for a task ([[karvonen2025saebench]]).

The third family measures **downstream tasks**: whether the dictionary can be used for something, such as finding a concept with a linear probe, removing a spurious correlation, editing an attribute or unlearning a domain. SAEBench groups its eight metrics into four capabilities: concept detection (sparse probing and feature absorption), interpretability (the [[automated interpretability score]]), reconstruction ([[loss recovered]]) and feature disentanglement (unlearning, spurious correlation removal, RAVEL and targeted probe perturbation) ([[karvonen2025saebench]]). Concept detection and feature disentanglement make up the third family; reconstruction and interpretability are the first two.

The scores disagree because they measure different properties. SAEBench finds that the Matryoshka architecture has a middling position on the frontier and the best scores on several concept-detection and disentanglement metrics, while BatchTopK is best on the frontier in the low-$L_0$ regime ([[The sparsity-fidelity frontier does not reliably indicate sparse autoencoder performance on downstream tasks]]). Reconstruction alone could in principle be perfect without being useful: the same paper notes that an infinite-width autoencoder with one active latent could achieve perfect reconstruction while giving no insight into the model's representations ([[karvonen2025saebench]]).

## The smallest model that shows it

Take the definition of [[loss recovered]]. Suppose the model's cross-entropy on a token is $H_{\mathrm{orig}} = 0.1$, zero ablation gives $H_0 = 10$, and the reconstruction gives $H^\star = 2$. Then

$$\mathrm{LR} = \frac{H^\star - H_0}{H_{\mathrm{orig}} - H_0} = \frac{2 - 10}{0.1 - 10} = 0.81.$$

The reconstructed model's cross-entropy is twenty times the original, yet the score is $0.81$. A high loss recovered says that the reconstruction is close to the original relative to zero ablation; it does not say that the reconstruction is close in absolute terms. The denominator is a baseline that can be far away, and the score is a statement about the distance from that baseline.

The smallest case in which the scores disagree is a pair of dictionaries. One is better on the frontier, the other on a downstream metric. SAEBench reports such a pair: in the low-$L_0$ regime BatchTopK is best on the frontier, and Matryoshka is middling there but best on five of the eight metrics, including feature absorption, RAVEL, sparse probing and spurious correlation removal ([[The sparsity-fidelity frontier does not reliably indicate sparse autoencoder performance on downstream tasks]]). There is no theorem that says which of the two is better. The benchmark's answer is that it depends on the application, and the paper says that the metrics cannot be combined into one score without an arbitrary weighting ([[karvonen2025saebench]]).

The frontier compares architectures at the same $L_0$, and the paper reports that the ranking of architectures changes with the $L_0$ regime ([[karvonen2025saebench]]). The second result makes the same point for the metrics: lower $L_0$ often improves the interpretability score, while higher $L_0$ improves loss recovered, RAVEL and targeted probe perturbation, and reduces feature absorption ([[Sparse autoencoder metrics prefer different levels of sparsity]]).

## Formal statement

Three quantities are at issue. The first is how much of the model's behaviour a reconstruction preserves.

![[Loss recovered]]

The frontier puts reconstruction against sparsity.

![[Sparsity-fidelity frontier]]

The second is whether a description of a latent predicts its activations.

![[Automated interpretability score]]

The claims about how the scores stand to one another are these. The first is that the frontier does not rank architectures in the same order as the downstream metrics.

![[The sparsity-fidelity frontier does not reliably indicate sparse autoencoder performance on downstream tasks]]

The second is that the metrics prefer different sparsity levels.

![[Sparse autoencoder metrics prefer different levels of sparsity]]

The third is that an autoencoder can find interpretable features for a task and still fall short of a supervised dictionary of the same task.

![[Sparse autoencoders fall short of supervised feature dictionaries on a task]]

## Evidence and limits

The benchmark behind the first two results is SAEBench. It trains over 200 sparse autoencoders of seven architectures at widths of 4k, 16k and 65k latents, on the residual stream of Gemma-2-2B and Pythia-160M, and evaluates them on eight metrics ([[karvonen2025saebench]]). Its own limitations are part of the evidence: the supervised metrics cover only concepts with reliable ground truth, which is a small subset of the concepts a language model may represent; some metrics are noisy; automated interpretability has often struggled to distinguish between architectures; and the metrics are on different scales, so the paper says they cannot be meaningfully combined into one score ([[karvonen2025saebench]]).

The interpretability score is not vacuous. Cunningham et al. find that the dictionary directions of a sparse autoencoder have higher automated interpretability scores than the neuron basis, random directions, PCA and ICA on average in the residual stream of Pythia-70M, though the advantage over ICA is comparable at layer 4 and minimal in the final layer, and that, on layer 11 of Pythia-410M, patching a smaller number of dictionary features than PCA components reaches a given divergence from the target output on indirect object identification ([[cunningham2023sparse]]; [[Sparse autoencoders recover more interpretable features than the neuron basis]]). The same paper reports that the dictionaries do not reconstruct the activations exactly, and that replacing the layer-2 activations of Pythia-70M with their reconstruction raises its perplexity on the Pile from 25 to 40; the evidence is for Pythia-70M and Pythia-410M, not for language models generally.

The task benchmark of Makelov et al. makes the gap between interpretability and usefulness explicit. On indirect object identification in GPT-2 small, supervised dictionaries built from the task's attributes approximate, control and interpret the task's activations well, and the sparse autoencoders find interpretable features but fall short of those dictionaries at reconstruction and control ([[makelov2024principled]]; [[Sparse autoencoders fall short of supervised feature dictionaries on a task]]). The supervised dictionaries are a skyline, not a ground truth of the model's features: they depend on a choice of attributes, and the paper says that other choices could be as consistent with the model's computation. The evidence is one task and one language model.

Gao et al. discuss the loss recovered score and warn that zero ablation makes the baseline loss very high, so even a poor reconstruction can score high, and they prefer the fraction of pretraining compute needed to train a model of comparable loss ([[gao2024scaling]]). The warning is about the same baseline that the toy calculation above uses: the score is relative, and a high value is not a certificate that the reconstruction is close to the original.

What the scores do not show is as important as what they do. A high interpretability score does not show that a latent is causally used by the model; a high loss recovered does not show that the reconstruction is close in absolute terms; and a good position on the frontier does not show that the dictionary is useful for a downstream task ([[karvonen2025saebench]]; [[cunningham2023sparse]]). The evidence on this page is for the residual stream of Gemma-2-2B, Pythia-70M, Pythia-410M and GPT-2 small, at the widths and sparsity levels that the papers report; the Pythia-160M suite appears only as the contrast in which the supervised metrics behave differently. None of the results is a theorem about language models generally.

## Relation to other ideas

The object being evaluated is the [[Sparse autoencoders|sparse autoencoder]], and the classical problem behind it is [[Sparse dictionary learning]]. The overcomplete dictionary is needed because the model represents more features than it has dimensions, which is [[Superposition]]; the [[Linear representation hypothesis]] is the assumption that those features are directions that a dictionary can recover ([[cunningham2023sparse]]).

The scores are also a test of that hypothesis. Sparse probing asks whether a concept is linearly readable from a few latents, and the interpretability score asks whether a description of a latent predicts its activations ([[Probing]]; [[Linear representation hypothesis]]). Neither shows that the model computes with the direction, which is the question of [[Causal abstraction]] and of the circuit work in [[Circuits and mechanistic interpretability]] ([[karvonen2025saebench]]; [[makelov2024principled]]).

Two failure modes are specific to the evaluation. [[Feature splitting and absorption]] is the tendency of a larger dictionary to split a general feature into finer ones, or to absorb a general feature into a specific one; SAEBench includes an absorption metric, and its scaling results show that absorption worsens with dictionary size for most architectures ([[karvonen2025saebench]]). [[Interpretability illusions]] are findings that look like mechanisms and are artefacts of the method; a high automated interpretability score is one place where such an illusion can arise, because the score measures whether a description predicts activations and not whether the latent is used.

The scaling laws of autoencoders are a different kind of evaluation from the scores here: they describe how reconstruction error falls with dictionary size and sparsity, not whether the dictionary is useful ([[gao2024scaling]]; [[Neural scaling laws]]). A reader who wants to know whether a sparse autoencoder is good for a task should look at the downstream metrics, and a reader who wants to know whether it reconstructs should look at the frontier; the two questions are not the same.
