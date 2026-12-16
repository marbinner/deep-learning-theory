---
type: paper
title: "The Forward-Forward Algorithm: Some Preliminary Investigations"
authors: [Geoffrey Hinton]
year: 2022
venue: "arXiv preprint arXiv:2212.13345"
arxiv: "2212.13345"
summary: Introduces the Forward-Forward algorithm, which replaces backpropagation with two forward passes on positive and negative data and a local goodness objective in every layer.
review: draft
---

## What it shows

- Introduces the Forward-Forward algorithm: each layer is trained greedily with its own objective to give high goodness to positive (real) data and low goodness to negative data, using two forward passes instead of a forward and a backward pass (Section 2). It uses the sum of squared activities as goodness and layer normalization to pass only the orientation to the next layer.
- Reports that a fully connected network with four hidden layers of 2000 ReLU units reaches $1.36\%$ test error on MNIST after 60 epochs, while backpropagation takes about 20 epochs to reach similar test performance (Section 3.3). With jittered MNIST training it reaches $0.64\%$ test error after 500 epochs, similar to a convolutional network trained with backpropagation.
- Reports results on CIFAR-10 with non-convolutional local-receptive-field networks in which FF is only slightly worse than backpropagation and the gap does not grow with the number of hidden layers (Section 4, Table 1).
- Describes recurrent and unsupervised variants, and notes that the algorithm can train layers whose forward computation contains an unknown black box because it never backpropagates through it (Sections 1 and 2).

## Limits

The paper presents preliminary experiments on small datasets and says the algorithm is somewhat slower than backpropagation and generalizes slightly worse on several toy problems, so it is unlikely to replace backpropagation where power is not an issue (Section 1). It states that how well FF scales to very large networks is open, and whether positive and negative phases can be separated remains an open question.
