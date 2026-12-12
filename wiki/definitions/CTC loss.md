---
type: definition
kind: object
family: loss
aliases: [CTC, connectionist temporal classification]
summary: "The loss of connectionist temporal classification, which trains a recurrent network on unsegmented input by the negative log-probability of the target, where that probability is summed over the alignments that collapse to it."
axis: objective
source: "[[graves2006]]"
locator: "Section 3.1, Equations (2) and (3); Section 4.2, Equation (12)"
task: likelihood
proper-scoring-rule:
review: draft
---

**Connectionist temporal classification** (CTC) is the use of a recurrent network to give a probability to a label sequence for an unsegmented input sequence, without an alignment between the two; the **CTC loss** is the loss with which such a network is trained. Let the input have length $T$ and let $z = (z_1, \dots, z_U)$ be a target sequence of length $U \le T$ over an alphabet $\mathcal{A}$ of labels. The network has a softmax output at each of the $T$ positions with one unit for each label of $\mathcal{A}$ and one more for a blank, so that given the input it gives a distribution over $\mathcal{A}' = \mathcal{A} \cup \{\text{blank}\}$ at each position $j$; write $\mathbb{P}_j(k)$ for the probability it gives to symbol $k$ there. A path $a = (a_1, \dots, a_T)$ is a sequence of $T$ symbols of $\mathcal{A}'$, and, under the assumption that the outputs at different positions are conditionally independent given the internal state of the network, its probability is

$$\mathbb{P}(a) = \prod_{j \in [T]} \mathbb{P}_j(a_j).$$

The map $\mathcal{C}$ removes the blanks and the repeated labels from a path, so that $\mathcal{C}(a)$ is a label sequence of length at most $T$, and the probability that the network gives to the target is the sum over the paths that collapse to it:

$$\mathbb{P}(z) = \sum_{a \,:\, \mathcal{C}(a) = z} \mathbb{P}(a).$$

The **CTC loss** on a pair of an input sequence and a target sequence is the negative logarithm of that probability, $\ell_{\mathrm{CTC}}(z) = -\log \mathbb{P}(z)$, and training minimises its sum over the training pairs; the source derives it from the principle of maximum likelihood.

```quote
A CTC network has a softmax output layer (Bridle, 1990) with one more unit than there are labels in $L$. The activations of the first $|L|$ units are interpreted as the probabilities of observing the corresponding labels at particular times. The activation of the extra unit is the probability of observing a 'blank', or no label. Together, these outputs define the probabilities of all possible ways of aligning all possible label sequences with the input sequence. The total probability of any one label sequence can then be found by summing the probabilities of its different alignments. [...] The objective function is derived from the principle of maximum likelihood. That is, minimising it maximises the log likelihoods of the target labellings.
```

> [!notation]
> - $T$ — the length of the input sequence.
> - $U$ — the length of the target sequence, at most $T$.
> - $\mathcal{A}$ — the alphabet: the finite set of labels.
> - $z$ — a target label sequence, $z = (z_1, \dots, z_U)$.
> - $a$ — a path: a sequence $a = (a_1, \dots, a_T)$ of labels and blanks.
> - $\mathcal{C}$ — the map that removes the blanks and the repeated labels from a path.
> - $\ell_{\mathrm{CTC}}$ — the CTC loss on a pair of an input sequence and a target sequence.

## Remarks

- The conditional independence of the outputs at different positions is an assumption of the model, given the internal state of the network. The source ensures it by requiring that no feedback connections exist from the output layer to itself or to the network (Section 3.1).
- The source writes the alphabet of labels as `L`, a path as `π`, the output at position `t` for label `k` as `y^t_k`, the map that collapses a path as `B`, and the objective as the sum of the losses over the training set (Equation 12). This note writes them $\mathcal{A}$, $a$, $\mathbb{P}_j(k)$, $\mathcal{C}$ and $\ell_{\mathrm{CTC}}$, because $L$ is the depth, $\mathcal{B}$ is the squared bias term of a risk, and $\pi$ is the circle constant in this wiki's notation, while $t$ is the training time.
- The source sums the loss over the training set and minimises it by gradient descent, with the gradient with respect to the network outputs computed by the forward-backward algorithm of Section 4.1. The loss does not fix how the labelling is recovered at inference; the source gives two approximate decoders, best-path decoding and prefix search, and says that it knows of no tractable exact decoder in general (Section 3.2).
