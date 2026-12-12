---
type: paper
aliases: [graves2006]
title: "Connectionist Temporal Classification: Labelling Unsegmented Sequence Data with Recurrent Neural Networks"
authors: [Alex Graves, Santiago Fernández, Faustino Gomez, Jürgen Schmidhuber]
year: 2006
venue: "Proceedings of the 23rd International Conference on Machine Learning (ICML 2006), pp. 369-376"
doi: 10.1145/1143844.1143891
url: https://www.cs.toronto.edu/~graves/icml_2006.pdf
summary: Introduces connectionist temporal classification, which gives the probability of a label sequence from unsegmented input by summing over alignments, and compares it on TIMIT with an HMM and an HMM-RNN hybrid.
review: draft
---

## What it shows

- A network for temporal classification can be read as a conditional distribution over label sequences: a softmax output layer has one unit per label and one more for a blank, and the outputs at the positions of the input sequence define the probability of every path of labels and blanks (Section 3.1, Equations 2 and 3).
- The probability of a labelling is the sum of the probabilities of all paths that become it when the blanks and the repeated labels are removed, so that no alignment between input and target is needed (Section 3.1, Equation 3).
- The objective is the negative log-probability of the target labellings over the training set, derived from the principle of maximum likelihood, and its gradient with respect to the network outputs is computed by the forward-backward dynamic program of Section 4.1 (Section 4, Equations 12 and 13); Equation 16 gives the gradient with respect to the unnormalised outputs.
- Exact decoding is not known to be tractable in general; two approximations are given, best-path decoding, which takes the most probable path, and prefix search, which expands the most probable prefixes and is exact given enough time (Section 3.2).
- On TIMIT, with a bidirectional LSTM network of 114,662 weights on 26 coefficients per frame, CTC reaches a label error rate of 31.47 % with best-path decoding and 30.51 % with prefix search, against 35.21 % for a context-dependent HMM and 33.84 % (31.57 % weighted) for an HMM-RNN hybrid (Section 5, Table 1).

## Limits

The paper gives no tractable exact decoding algorithm and says so; the decoder used in the experiment is an approximation with a heuristic that separates the output sequence at strongly predicted blanks, and the paper says it fails in some cases (Section 3.2). The comparison with the HMM and the hybrid is one task, TIMIT phoneme recognition, with one network architecture; the paper says any other architecture could have been used (Section 5). The label error rate is the normalised edit distance (Section 2.1).
