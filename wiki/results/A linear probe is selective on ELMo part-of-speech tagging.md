---
type: result
summary: On the first contextual layer of ELMo, a linear probe reaches a part-of-speech control accuracy of 71.2 against a linguistic accuracy of 97.2, and an MLP probe of the same representations reaches 92.8 and 97.3.
rigor: empirical
provenance: published
source: "[[hewitt2019designing]]"
locator: "Section 3.5 and Table 1"
assumes: ["[[Penn Treebank]]", "[[Control task]]", "[[Part-of-speech control task label behaviour]]", "[[Adam]]"]
unreported: [initialization]
models: []
architectures: ["[[Recurrent networks]]"]
about: ["[[Linear probes]]"]
review: draft
---

A linear probe on the first contextual layer of ELMo, trained on English part-of-speech tagging with default hyperparameters, reaches $97.2$ accuracy on the linguistic task and $71.2$ on its [[Control task|control task]], a [[Probe selectivity|selectivity]] of $26.0$. An MLP probe with one hidden layer of 1000 ReLU units on the same representations reaches $97.3$ and $92.8$, a selectivity of $4.5$. The control labels are random by word type, and the paper's ceiling on control accuracy is the fraction of evaluation tokens whose types occur in the training set, plus chance accuracy on the rest; both probe families reach high control accuracy, and the paper reads the small linguistic-accuracy gain of the MLP over the linear probe as explained by increased probe expressivity, and notes that bilinear and linear probes themselves show a significant capacity for memorization.

```quote
We find that linear probes achieve similar part-of-speech accuracies to MLPs ($97.2$ compared to $97.3$) with substantially higher selectivity ($26.0$ vs $4.50$). [...] Thus, with no regularization, modest gains in linguistic task accuracy through MLP probes over linear/bilinear probes are tempered by losses in selectivity. Bilinear and linear probes themselves show a significant capacity for memorization.
```

## Method

The probes are trained on the Penn Treebank with its standard parsing splits, on the first contextual layer of the 5.5 billion-word pretrained ELMo, which the paper writes `ELMo1`. The linear probe is a multiclass softmax model $y_i \sim \mathrm{softmax}(A h_i + b)$ of the representation; the MLP probe has one hidden layer of 1000 units with a ReLU nonlinearity, and neither has dropout. Both are trained with Adam, with the learning rate halved after an epoch without a new minimum on the development set and training stopped when four such epochs occur in a row. Accuracy is reported on the development set. The control task assigns each word type one of the 45 part-of-speech tags at random, sampled from the empirical token distribution of the tags, so its marginal label distribution matches the linguistic task.

> [!notation]
> - $A$ — the weight matrix of the linear probe's softmax model, one row per tag.
> - $\mathrm{softmax}$ — the softmax of a vector of scores: it exponentiates each entry and divides by the sum.

## Remarks

The finding is comparative: the linear probe is not more accurate than the MLP on the linguistic task, and the difference between them is in how much of the linguistic accuracy the control task can also produce. The paper reports that the most selective probes of those tested, even after careful complexity control, are linear or bilinear models (Section 3.6), and that on dependency edge prediction the bilinear probe under $0.4$ dropout reaches $16.7$ selectivity and the bilinear probe with default hyperparameters reaches $6.6$, against $-0.7$ for the MLP-1 probe with default hyperparameters (Section 3.5, Table 1).

The source reports the linear probe's selectivity as $26.0$ in the text and $4.50$ for the MLP; the difference of the two linguistic accuracies is $0.1$ points. The probes are on the first contextual layer of a bidirectional LSTM, on one treebank, and the paper's own reading is that most of the part-of-speech information of ELMo is extractable linearly while some information about syntactic trees is not available to a bilinear function (Section 3.6).
