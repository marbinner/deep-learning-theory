---
type: paper
title: "Matching Networks for One Shot Learning"
authors: [Oriol Vinyals, Charles Blundell, Timothy Lillicrap, Koray Kavukcuoglu, Daan Wierstra]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1606.04080"
summary: Introduces Matching Networks, which classify a query from a small labelled support set by an attention-weighted nearest-neighbour rule, and introduces miniImageNet and one-shot tasks on ImageNet, Omniglot and the Penn Treebank.
review: draft
---

## What it shows

- Proposes Matching Networks, which map a support set of a few labelled examples to a classifier and predict a query's label as an attention-weighted sum of the labels in the support set, with the attention kernel a softmax over the cosine distance of embeddings of the query and the support examples (Section 2.1 and 2.1.1, Eq. (1)).
- Trains the network on episodes that match the test condition: a label set is drawn from a task distribution, and the network minimizes the negative log-likelihood of a batch conditioned on a support set from the same labels (Section 2.2, Eq. (2)).
- Introduces miniImageNet, a 100-class subset of ImageNet of 60,000 colour images of 84 by 84 pixels with 600 examples per class, split into 80 training classes and 20 test classes (Section 4.1.2, Appendix B).
- Reports 5-way one-shot accuracy on miniImageNet of 41.2% for the plain model and 46.6% with full context embeddings and fine tuning, against 36.2% to 38.4% for the baseline classifiers (Table 2), and improves one-shot accuracy on full ImageNet from 87.6% to 93.2% (Table 3, abstract).
- Defines a one-shot language task on the Penn Treebank, where a missing word is chosen among the words of a support set of sentences (Section 4.1.3).

## Limits

The paper proves no theorem about Matching Networks or about few-shot learning: its claims are the model, the training procedure and the accuracies it measures on its three tasks. Its full ImageNet experiments use Inception feature extractors pretrained on the appropriate class subset (Section 4.1.2), so its one-shot results there are not from a network trained only on the few-shot episodes. The paper reports that the model degrades on the dogs subset of ImageNet, which it attributes to the fine-grained label distribution (Section 4.1.2).
