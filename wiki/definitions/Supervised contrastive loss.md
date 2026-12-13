---
type: definition
kind: object
family: loss
aliases: [SupCon]
summary: "A contrastive loss whose positives are the examples of the same class."
axis: objective
source: "[[khosla2020supervised]]"
locator: "Section 3.2.2, Equation 2"
task: contrastive
proper-scoring-rule:
review: draft
---

The **supervised contrastive loss** (SupCon) of [[khosla2020supervised]] trains the projection network of the framework of Section 3.1 of the source, whose output $z$ for each augmented view lies on the unit hypersphere. From $N$ randomly sampled sample/label pairs the source builds a multiviewed batch: $2N$ augmented samples $\tilde{x}_\ell$, the $\ell$-th indexed by $\ell \in \mathcal{I}$, with label $\tilde{y}_\ell$. The loss of the anchor $\tilde{x}_i$ averages, over the positives $p$ of $i$ in the batch — the samples whose label equals $\tilde{y}_i$ — the negative logarithm of the softmax that the temperature-scaled inner products $z_i^\top z_a$ of the anchor with the other examples $a$ of the batch define:

$$\ell_{\mathrm{SupCon}} = \sum_{i \in \mathcal{I}} \frac{-1}{|P(i)|} \sum_{p \in P(i)} \log \frac{\exp\bigl(z_i^\top z_p / \tau\bigr)}{\sum_{a \in A(i)} \exp\bigl(z_i^\top z_a / \tau\bigr)}$$

where $P(i)$ is the set of positives of $i$, $A(i) = \mathcal{I} \setminus \{i\}$ the other examples of the batch, and $\tau$ a scalar temperature. The source states a second variant, Eq. 3, in which the summation over the positives sits inside the logarithm, and shows that the form above performs better: 78.7% against 67.4% top-1 on ImageNet with ResNet-50 at batch size 6144 (Table 1). It considers only this form throughout the rest of the paper.

> [!notation]
> - $\ell_{\mathrm{SupCon}}$ — the supervised contrastive loss of a multiviewed batch.
> - $\mathcal{I}$ — the index set of the multiviewed batch, $\mathcal{I} = \{1, \dots, 2N\}$. The source writes it `I`.
> - $N$ — the number of sample/label pairs of the batch; the multiviewed batch has $2N$ augmented samples.
> - $\tilde{x}$ — an augmented input: a random augmentation of one of the $N$ sampled inputs.
> - $\tilde{y}$ — the label of an augmented input: the label of the sample it was augmented from.
> - $z$ — the embedding of an augmented input: the output of the projection network, normalized to lie on the unit hypersphere. $z_i$ is the embedding of the anchor, $z_p$ that of a positive and $z_a$ that of another example of the batch.
> - $\tau$ — the temperature of the loss, a positive scalar.
> - $P(i)$ — the set of indices of the positives of the anchor $i$ in the multiviewed batch, $P(i) = \{p \in A(i) : \tilde{y}_p = \tilde{y}_i\}$.
> - $A(i)$ — the set of indices of the examples of the multiviewed batch other than the anchor: $A(i) = \mathcal{I} \setminus \{i\}$.
> - $a$ — the summation index over the examples of $A(i)$, which the denominator sums over.

```quote
For a set of $N$ randomly sampled sample/label pairs, $\{\boldsymbol{x}_{k},\boldsymbol{y}_{k}\}_{k=1...N}$, the corresponding batch used for training consists of $2N$ pairs, $\{\boldsymbol{\tilde{x}}_{\ell},\boldsymbol{\tilde{y}}_{\ell}\}_{\ell=1...2N}$, where $\boldsymbol{\tilde{x}}_{2k}$ and $\boldsymbol{\tilde{x}}_{2k-1}$ are two random augmentations (a.k.a., “views”) of $\boldsymbol{x}_{k}$ ($k=1...N$) and $\boldsymbol{\tilde{y}}_{2k-1}=\boldsymbol{\tilde{y}}_{2k}=\boldsymbol{y}_{k}$. [...] For supervised learning, the contrastive loss in Eq. 1 is incapable of handling the case where, due to the presence of labels, more than one sample is known to belong to the same class. Generalization to an arbitrary numbers of positives, though, leads to a choice between multiple possible functions. Eqs. 2 and 3 present the two most straightforward ways to generalize Eq. 1 to incorporate supervision. [...] Here, $P(i)\equiv\{p\in A(i):\boldsymbol{\tilde{y}}_{p}=\boldsymbol{\tilde{y}}_{i}\}$ is the set of indices of all positives in the multiviewed batch distinct from $i$, and $|P(i)|$ is its cardinality. In Eq. 2, the summation over positives is located outside of the $\log$ ($\mathcal{L}_{out}^{sup}$) while in Eq. 3, the summation is located inside of the $\log$ ($\mathcal{L}_{in}^{sup}$).
```

## Remarks

- The source writes the loss of the batch as `\mathcal{L}_{out}^{sup}` and its per-anchor part as `\mathcal{L}_{out,i}^{sup}`, with the summation over the positives outside the logarithm; the second variant of Eq. 3, with the summation inside, is `\mathcal{L}_{in}^{sup}`. This note writes the loss $\ell_{\mathrm{SupCon}}$ after the name the source gives it, SupCon. The source writes the embeddings as bold `z` normalized on the unit hypersphere, the index set as `I`, the temperature as `τ`, the inner product with `•`; this note writes the embeddings $z$, the index set $\mathcal{I}$, the temperature $\tau$, and the inner product $z_i^\top z_p$, because $I$ is the wiki's identity matrix.
- The source's framework computes the loss on the outputs of a projection network that is discarded at inference time, after an encoder whose normalized activations are the representation; the encoder and the projection network are pretrained with the loss, and a linear classifier is then trained on the frozen representations with cross-entropy (Sections 3.1 and 4.5). The loss is the pretraining objective, not the final classifier.
- The source shows the loss generalizes the triplet loss and the N-pair loss: with one positive and one negative it is the triplet loss, and with one positive and many negatives it is the N-pair loss (Section 3.2.3). The source's own derivations carry conditions the main-text sentence drops: the triplet form holds under the assumption that the anchor and the positive are more aligned than the anchor and the negative, and to first order in $\tau$, giving a triplet loss with margin $2\tau$ (Supplementary Section 8); the N-pair form holds with the positive drawn from a sample image different from the anchor's, same label, and at temperature $\tau = 1$, while the experiments use $\tau = 0.1$ (Supplementary Section 9; Section 4.5). It has an implicit hard positive/negative mining structure that needs no explicit hard mining (Section 3.2.2; Supplementary Section 7).
- The source uses a temperature of $\tau = 0.1$ in all its experiments, and shows the temperature trades off the smoothness of the gradients against hard positive/negative mining (Section 4.5; Supplementary Section 10). These are settings of the experiments, not part of the definition.
- The family property `proper-scoring-rule` is left empty: the source says nothing about whether the expectation of this loss is smallest at the true distribution of labels.