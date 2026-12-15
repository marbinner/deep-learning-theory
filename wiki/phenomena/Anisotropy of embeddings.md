---
type: phenomenon
summary: "The embeddings of a trained language model occupy a narrow cone, so that unrelated tokens have a high cosine similarity."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> In pretrained and trained language models, the representations of unrelated words are not directionally uniform: they occupy a narrow cone, so that two randomly chosen words have a high average cosine similarity, and in the last layer of GPT-2 that similarity is almost perfect.

**Anisotropy of embeddings** is the observation that the word representations of a trained language model are not spread evenly over directions: they crowd into a narrow cone, so the cosine similarity of two unrelated words is far above what directionally uniform representations would give. [[ethayarajh2019contextual]] measured it on the pretrained representations of ELMo, BERT and GPT-2 and found it in every non-input layer of all three, growing with depth; [[gao2019representation]] found the same shape in the tied embeddings of generation models trained from scratch and named it the representation degeneration problem, and [[yu2022rare]] traced it to the gradients of the rarest tokens. It matters because the cone costs the model expressiveness — words that should be far apart are not — and because the same measurements show that the anisotropy is what makes a static embedding look like it explains a word's representations, which it does not.

## The phenomenon

The measurements are of the average cosine similarity between the representations of two words drawn uniformly at random from the corpus: zero for directionally uniform representations, and close to 1 when the representations occupy a narrow cone. On the pretrained representations of three language models, measured on the sentences of the SemEval semantic textual similarity tasks:

![[Contextualized word representations of BERT, ELMo and GPT-2 are anisotropic]]

The same shape appears in models trained from scratch, in the tied embedding matrix of a generation model:

![[The tied embedding of a generation model lies in a narrow cone]]

and the degeneration is carried by the rarest tokens of the vocabulary:

![[Freezing the embeddings of rare tokens keeps the embedding matrix of a trained transformer isotropic]]

## The smallest model that shows it

No trained model smaller than the ones above shows it on its own, but the shape of the mechanism is proved in the simplest setting that contains it: one word's embedding, optimized against fixed hidden states. In a tied softmax model, the log-likelihood pulls the embedding of a word that does not occur in the corpus to infinity whenever the hidden states of the corpus admit a uniformly negative direction:

![[The row of a word that does not occur in a tied model diverges]]

and such a direction exists exactly when the convex hull of the hidden states misses the origin:

![[The set of uniformly negative directions is nonempty exactly when the convex hull of the hidden states excludes the origin]]

The set of uniformly negative directions of the hidden states is convex (part A of the first theorem), which is what makes the embeddings crowd into one convex cone rather than merely grow.

## Explanations

The source that explains the phenomenon proves where it comes from in the optimization of a rare word. Its loss splits into the sentences without the word, which are convex in its embedding, and the sentences with it, which are bounded and smooth; when the first carries most of the weight, the optimum of the full loss stays near the optimum of the convex part:

![[The optimum of a rare word's embedding stays near the optimum of the sentences without it]]

Two low-frequency words have largely overlapping sets of sentences without them, so their convex parts are similar and their optima close, which the paper reads as the reason rare words' embeddings end up near each other (its Section 4.2). The paper's empirical follow-up locates the mechanism in training: freezing the rare embeddings keeps the whole matrix isotropic, and the gradient part that pushes a rare embedding away from the hidden states whose targets are not rare is what the source calls the bedrock cause of the degeneration (its Section 3.3).

The anisotropy of the contextualized representations is explained by none of this: [[ethayarajh2019contextual]] measures it and attributes the geometry to the anisotropy of static embeddings reported earlier, but trains nothing and offers no mechanism. What would tell the two apart is a measurement of the tied embedding matrix of a model of the Ethayarajh kind, or of its rare-token gradients; neither source reports one.

## How robust is it?

The phenomenon is reported across three pre-trained models of different families — a biLSTM language model, a masked encoder and a decoder-only transformer — and across two further settings: models trained from scratch on translation and language modelling with tied embeddings, and a six-layer decoder trained on WikiText-103. It is not uniform within a model: it is smallest, and in ELMo absent, at the input layer, and grows with depth, so the claim is about the contextual layers, not about every layer. The exceptions are recorded where they were found: ELMo's input layer is directionally uniform, and BERT's penultimate layer breaks the rising trend ([[ethayarajh2019contextual]], Figure 1).

The mechanism's reach is narrower than the phenomenon's. The proved statements are about one embedding against fixed hidden states, with no $\ell_2$ penalty — which the source itself notes rules the unbounded optimum out — and about the convex part of a rare word's loss being strongly convex, which it assumes. The almost-sure exclusion of the origin under layer normalization is argued under mild conditions and verified empirically, not proved for trained models.

## What is not understood

What produces the anisotropy of the contextualized representations of ELMo, BERT and GPT-2 is not measured: no source trains the models it measures, and no source measures the tied embedding matrix of a model whose anisotropy it explains. The link between the cone and worse generation is correlational in both sources that mitigate it: the cosine regulariser of [[gao2019representation]] and the gradient gating of [[yu2022rare]] improve perplexity and BLEU together with the isotropy measure, without isolating the cone as the cause.

The relation between the two measurements of the phenomenon is also open: the average cosine similarity of random words, which [[ethayarajh2019contextual]] measures on contextual layers, and the isotropy measure of [[yu2022rare]], which it measures on the embedding matrix, describe the same crowd of vectors by different quantities, and no source compares them on one model. Whether the anisotropy of the input embedding matrix carries into the contextual layers, or arises in them, is not reported by any source.

## See also

- [[Dimensional collapse]], for representations that occupy only a low-dimensional subspace of the space available.
- [[Low-rank bias]], for the tendency of trained weight matrices and representations to have low effective rank.
- [[Weight tying]], for the architecture on which the proved statements about the mechanism hold.