---
type: paper
title: "Universal Neurons in GPT2 Language Models"
authors: [Wes Gurnee, Theo Horsley, Zifan Carl Guo, Tara Rezaei Kheirkhah, Qinyi Sun, Will Hathaway, Neel Nanda, Dimitris Bertsimas]
year: 2024
venue: "Transactions on Machine Learning Research (TMLR), 2024"
arxiv: "2401.12181"
summary: Correlates the activations of every neuron pair across five GPT-2 models trained from different random seeds and finds that 1 to 5 percent of neurons are universal, interpretable and functionally consistent.
review: draft
---

## What it shows

- Defines the excess correlation of a neuron as its mean maximum correlation with neurons of other models minus its mean maximum baseline correlation with a random rotation of a layer, and calls a neuron universal when the excess correlation is above 0.5 (Equations 2 and 3, Section 4.1).
- Computes the correlations over 100 million tokens of the Pile test set for every neuron pair across five seeds of GPT-2 small, GPT-2 medium and Pythia-160M, and finds that 1-5% of neurons are universal: 1.23% in GPT-2 medium, 1.26% in Pythia-160M and 4.16% in GPT-2 small (Section 4.1 and Figure 2).
- Finds that universal neurons have large weight norm, a large negative input bias and high pre-activation skew and kurtosis, properties that the authors read as signs of monosemanticity (Section 4.2).
- Groups the universal neurons into a few families — unigram, alphabet, previous-token, position, syntax and semantic neurons — and reports that 18 of the 26 English letters have alphabet neurons (Section 4.3).
- Finds consistent functional roles in the weights: prediction, suppression and partition neurons in late layers, entropy and anti-entropy neurons that use the final layer norm, and attention deactivation neurons that control attention to the beginning-of-sequence token (Section 5).
- Reports that the fraction of universal neurons differs between model sizes, with GPT-2 small an outlier at 4.16%, and leaves open whether the fraction falls with scale (Section 6.3).

## Limits

The models are small, of 160 million to 410 million parameters, and only five seeds of each are compared, each set within one model family: GPT-2 small and GPT-2 medium on OpenWebText and Pythia-160M on the Pile (Table 1). The authors say that universality across model families is made difficult by tokenization differences. The study measures universality of the neuron basis, not of an overcomplete feature basis, and the authors note that individual neurons are often polysemantic. Much of the interpretation is manual or rests on automated tests, and the paper does not show that the universal neurons are used by the network in the way their interpretation suggests, except through the interventions of Section 5.