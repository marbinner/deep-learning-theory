---
type: result
summary: A 10-dimensional one-layer LSTM trained on the counting languages generalizes to longer strings and uses counting dimensions, while a GRU of the same size does not.
rigor: empirical
provenance: published
source: "[[weiss2018practical]]"
locator: "Section 5"
assumes: ["[[Counting languages]]", "[[Stochastic gradient descent (definition)]]", "[[Training on shorter sequences than tested]]"]
unreported: ["initialization"]
shows: ["[[Counting behavior]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

A 10-dimensional, one-layer LSTM and a GRU of the same size were trained by stochastic gradient descent to recognize the [[Counting languages]], on block lengths $n$ up to 100 for the two-block language and up to 50 for the three-block language. On test strings longer than the training range, the LSTM generalizes well up to block length $n=256$ for the two-block language, and the LSTM's cell state has dimensions that increment and decrement as counters; the GRU does not capture the counting solution even within its training range, and it stops accepting the two-block language above $n=198$. The finding shows [[Counting behavior]] in the LSTM under this training protocol.

```quote
On $a^{n}b^{n}$, the LSTM generalizes well up to $n=256$, after which it accumulates a deviation making it reject $a^{n}b^{n}$ but recognize $a^{n}b^{n+1}$ for a while, until the deviation grows. [...] The GRU does not capture the desired concept even within its training domain: accepting $a^{n}b^{n+1}$ for $n>38$, and also accepting $a^{n}b^{n+2}$ for $n>97$. It stops accepting $a^{n}b^{n}$ for $n>198$.
```

## Method

The networks have one layer and a hidden or cell state of 10 dimensions. They are trained in DyNet with the SGD optimizer, on positive examples sampled from the language and negative examples whose block lengths differ in at least one place, until 100% development accuracy (Section 5). The training range is $n\le 100$ for the two-block language and $n\le 50$ for the three-block language; the test strings are longer. The paper reports accuracies on 1,000-sample test sets: 100% and 98.6% for the LSTM on the two- and three-block languages, against 87.0% and 86.9% for the GRU (Section 5). The objective — classify the words of the two languages, with positive examples sampled from the language and negative ones whose block lengths differ — is the footnote 6 of Section 5. The initialization and the loss function are not reported; the words "loss" and "objective" do not occur in the paper.

## Remarks

The LSTM's counting is imperfect: beyond the ranges above it accumulates a deviation and misclassifies, and the paper says so. The finding is about these two tasks and this training protocol, not about every LSTM or every counting language. It supports the theoretical statement that an LSTM can implement a counter ([[Long short-term memory networks have unbounded counter state]]) but does not prove it for the trained network.
