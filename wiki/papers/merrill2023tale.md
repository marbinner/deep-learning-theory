---
type: paper
title: "A Tale of Two Circuits: Grokking as Competition of Sparse and Dense Subnetworks"
authors: ["William Merrill", "Nikolaos Tsilivis", "Aman Shukla"]
year: 2023
venue: "Workshop on Understanding Foundation Models at ICLR 2023"
arxiv: "2303.11873"
summary: "Follows single neurons through grokking on sparse parity: at the transition a handful of neurons grow in norm and take over the predictions, while the rest of the network decays."
review: draft
---

## What it shows

- A two-layer ReLU network of width 1000 trained on 1000 samples of a parity of 3 out of 40 bits groks, in accuracy and in loss (Section 3, Figure 2).
- The number of neurons that suffice to reproduce the network's predictions falls by orders of magnitude at the time of the transition. The authors attribute this directly to the penalty on the norm, which takes effect once the data term of the loss is almost zero (Section 3.1, Figure 2).
- The neurons that end up in this small set have a similar average norm to the others until slightly before the transition, and then grow rapidly. At the transition they come to explain the predictions of the whole network, and the accuracy of the rest degrades (Section 3.2, Figure 3).
- Over five runs the small set has 6, 6, 6, 8 and 8 neurons. The authors give constructions that compute the parity of 3 bits with 8 and with 6 neurons, and speculate that the network implements a variant of them (Section 3.3, Appendix D).
- On modular addition the accuracy before the transition is above chance and matches what swapping the two summands gives, so the early network does not strictly memorise (Section 3.3, Figure 4).

## Limits

- One architecture and one task carry the analysis of the neurons, with repeats at a smaller weight decay and at a parity of 4 bits (Appendix C).
- That norm growth causes the transition is the authors' belief ("likely a causal effect"); no experiment intervenes on the norm of the neurons.
- The test set has 100 points, and the initialization is not reported.
- The number of neurons is matched to the constructions by counting; the circuit itself is not read out of the weights.
