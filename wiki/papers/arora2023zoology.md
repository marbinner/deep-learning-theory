---
type: paper
title: "Zoology: Measuring and Improving Recall in Efficient Language Models"
authors: ["Simran Arora", "Sabri Eyuboglu", "Aman Timalsina", "Isys Johnson", "Michael Poli", "James Zou", "Atri Rudra", "Christopher Ré"]
year: 2023
venue: "arXiv preprint"
arxiv: "2312.04927"
summary: Finds that associative recall accounts for most of the perplexity gap between gated-convolution language models and attention, defines multi-query associative recall, and bounds the size a gated convolution needs to solve it.
review: draft
---

## What it shows

- **Associative recall is most of the gap on real text** (Section 3.1, Table 1). Pretraining 17 models of 70M to 360M parameters on 10B tokens of the Pile, the gated-convolution architectures trail attention by up to 2.1 perplexity points, and errors on tokens that are a repeated bigram of the context — the paper's "AR hits", 6.4% of the Pile tokens — account for 82% of that gap on average. A 70M-parameter attention model predicts AR hits better than a 1.4B-parameter Hyena model twenty times its size (Tables 1 and 5).
- **Multi-query associative recall** (Definition 3.1). A stream of tokens of a vocabulary in which, at every position $i$, the model outputs the token that follows the earlier position whose token equals the one at $i$; the source says nothing of the output at a position whose token appears nowhere earlier, and writes the task `Mqar`. Its synthetic procedure (Appendix E, Procedure 1) writes a number of key-value pairs at the start and repeats each key later at a distance drawn from a power law, so that the number of distinct interaction distances grows with the length of the sequence.
- **A minimal gated convolution simulates the class** (Theorem 4.2). The BaseConv operator, one elementwise product of a linear projection with a convolution, represents any arithmetic circuit of a given size and depth with a number of parameters and a number of layers that grow with the product of the two, up to a poly-logarithmic blow-up.
- **Attention solves the task with a size independent of the sequence length** (Proposition 4.3, and Proposition H.27 in the appendix). With inputs of dimension three times the vocabulary size, attention, softmax or not, solves the task with a number of parameters quadratic in the vocabulary size, a run time quadratic in the length of the sequence and $O(1)$ layers.
- **A gated convolution with data-independent filters needs poly-logarithmic layers** (Theorem 4.4): with inputs whose dimension is logarithmic in the vocabulary size it solves the task with a number of parameters and a run time that grow linearly in the length of the sequence times the logarithm of the vocabulary size, in poly-logarithmically many layers; with input-dependent filters it uses a number of parameters that grows with the number of distinct interaction distances in $O(1)$ layers (Theorem 4.5).
- **In experiments the dimension must grow with the length for gated convolutions and not for attention** (Section 4.3, Claims 1 and 2). On synthetic data with a vocabulary of 8,192, two-layer models trained for 64 epochs (Appendix E.2), attention reaches the task at a constant dimension of 64 at every length from 64 to 512, while no gated convolution exceeds 0.9 accuracy unless the dimension is at least the sequence length; input-dependent filters close part of the gap.
- **Gated recurrences grow with the number of pairs, not the length** (Appendix F and Appendix H.6): a recurrence whose state is a square matrix needs a hidden-state dimension that grows with the number of key-value pairs to recall, while attention's does not.
- **A small amount of input-dependence closes the gap on the Pile** (Section 5): inserting an input-dependent operator on the repeated-bigram positions at fewer than 10% of the layers outperforms the transformer baseline and closes more than 80% of the perplexity gap on those positions.

## Limits

- The theorems are existence statements about constructions: the weights of the BaseConv, attention or RetNet solutions are written down, and the paper says they "could in principle be learned", without proving that training finds them (Section 4.2).
- The empirical scaling is measured at two layers, on synthetic data with a vocabulary of 8,192, sequence lengths from 64 to 512 and four learning rates, reporting the best test accuracy over a sweep; the paper's own synthetic experiments fix the number of layers at two (Appendix E.2).
- The claim that associative recall causes the gap rests on a heuristic: a token counts as an AR hit when it is an $n$-gram repeated in the context (Section 3.1, footnote 1).
- The theoretical bounds are in terms of the model dimension and the number of layers, not of a state size in bits, and no theorem bounds the state of a trained model on the task.
- The paper is a preprint of December 2023; the version read here is the first, and its numbers are at the sizes it trained.