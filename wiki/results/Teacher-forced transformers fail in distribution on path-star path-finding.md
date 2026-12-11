---
type: result
summary: Transformers trained by teacher forcing on path-star path-finding reach about the accuracy of guessing a path, one over the degree, on held-out graphs drawn from the training distribution.
rigor: empirical
provenance: published
source: "[[bachmann2024pitfalls]]"
locator: "Section 5.1, Table 2"
assumes: ["[[Path-star graph path-finding]]", "[[Teacher-forced next-token objective]]", "[[AdamW]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Next-token prediction]]"]
review: draft
---

A transformer trained by teacher forcing on [[Path-star graph path-finding]], with 200,000 training graphs drawn from the same distribution as the test graphs, reaches about $1/D$ exact-match accuracy on held-out graphs, the accuracy of choosing one of the $D$ paths at random. On graphs with $D = 2, 2, 5, 10$ paths of $5, 20, 5, 5$ edges, a GPT-Mini trained from scratch reaches 49.8, 49.1, 19.1 and 8.1 per cent, and a pretrained GPT-2 large reaches 48.9, 49.2, 19.4 and 10.3 per cent. On graphs of degree 20, on which the models do not fit the training data, they reach 0.0 and 3.5 per cent.

```quote
As observed, all models (even when pre-trained) struggle to learn the task accurately. The accuracies are precisely limited to the value when uniformly guessing a path from ${v}_{\tt{start}}$ i.e., $\approx\frac{1}{d}$, thus establishing complete in-distribution failure. This is so even when trained to fit sample sizes up to $200k$ to $100\%$ accuracy, and despite the fact that the training and test graphs have identical topology.
```

## Method

Empirical. The graphs are $G_{D,h}(N)$: a central node with $D$ paths of $h$ edges leaving it, a unique path ending at the goal, node labels drawn uniformly from $\{0, \dots, N-1\}$ with $N = 100$, and the order of the edges in the adjacency list shuffled. Training and test graphs are drawn from the same distribution with the same topology, 200,000 training graphs per setting, and accuracy is the fraction of test graphs on which the autoregressively generated answer matches the path token for token. The transformers are GPT-Mini, 12 layers of width 384 with 6 attention heads, trained from scratch, and GPT-2 large, 36 layers of width 1280 with 20 heads; both are trained with AdamW at a learning rate of $5 \times 10^{-4}$ for the former and $10^{-4}$ for the latter, with weight decay $0.01$, until the training graphs are fit to 100 per cent accuracy, for up to 500 epochs for GPT-Mini and about 10 for GPT-2 large.

## Remarks

- The source reports the same failure for [[Mamba]], a recurrent architecture it trains from scratch with 12 layers of width 784; the statement names only the transformers.
- Two interventions change the outcome. Training the same models to predict the reversed path raises the accuracy to between 96.2 and 100 per cent on the graphs of degree at most 10 (Table 4), and teacherless training, which feeds dummy tokens in place of the answer prefix, solves most of those graphs for pretrained GPT-2 large, but for the models trained from scratch only GPT-Mini on the simplest graph, $G_{2,5}$ (99.9 per cent), while Mamba fits none of them (Table 3).
- The failure is in distribution: the topology and the distribution of the test graphs are those of the training graphs, and the labels and the order of the adjacency list differ, so a model that fits the training data has to compute the path rather than look it up.
- The statement reports the accuracy of the whole answer. The paper also measures the two mechanisms behind it: the models follow the revealed prefix of the answer, with a cheating accuracy near 100 per cent on the graphs they fit (Table 1), and they predict the first node after the start at about $1/D$ (Section 5.1, Fig. 4).
