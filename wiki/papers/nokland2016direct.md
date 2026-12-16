---
type: paper
title: "Direct Feedback Alignment Provides Learning in Deep Neural Networks"
authors: [Arild Nøkland]
year: 2016
venue: "Advances in Neural Information Processing Systems 29 (NIPS 2016)"
arxiv: "1609.01596"
summary: Introduces direct feedback alignment, which sends the output error to every hidden layer through fixed random matrices, and compares it with backpropagation on MNIST and CIFAR.
review: draft
---

## What it shows

- Introduces direct feedback alignment (DFA): each hidden layer receives its update direction directly from the output error through a fixed random matrix, instead of propagating the error layer by layer (Section 2, Eq. (8); see [[Direct feedback alignment]]). It also describes indirect feedback alignment, where only the first hidden layer receives a direct random feedback and the higher layers propagate it forward.
- States a layer-wise alignment theorem: if the update directions are constant per data point and the alignment criterion is positive, the prescribed update points within $90^\circ$ of the backpropagated gradient and is a descending direction for the layer-wise criterion (Theorem 1). The theorem does not say that training converges or drives the error to zero.
- Evaluates DFA, feedback alignment and backpropagation on MNIST, CIFAR-10 and CIFAR-100 with fully connected tanh networks, binary cross-entropy loss and RMSprop, using zero initialization for FA and DFA and ReLU-compatible random initialization for BP/ReLU. On fully connected networks the test errors of DFA are close to those of BP, and DFA plus dropout reaches $1.45\%$ error on permutation-invariant MNIST (Table 1).
- Reports that only DFA was able to train a 100-hidden-layer tanh network under the simple initialization used, and that on the convolutional CIFAR networks BP is clearly better than FA and DFA (Tables 2 and 3, Section 4).

## Limits

The alignment theorem gives a local descent direction under an assumption of constant update directions; it proves neither convergence nor reduction of error to zero. The experiments use a small set of fully connected and convolutional architectures, a single optimizer and a simple initialization scheme; the paper notes that the fully connected results lag BP a little and that BP is clearly best on the convolutional networks.
