---
type: result
summary: A fine-tuned BERT model realizes the natural logic causal model of MQNLI on a substantial subset of the examples, where the largest reported subset is for the object noun phrase.
rigor: empirical
provenance: published
source: "[[geiger2021causal]]"
locator: "Section 5.1, Table 1"
assumes: ["[[MQNLI dataset]]", "[[Fine-tuning (definition)]]", "[[Pretrained language model initialization]]"]
architectures: ["[[Transformers]]"]
unreported: [objective]
shows: ["[[Constructive abstraction]]"]
review: draft
---

On the [[MQNLI dataset]], a BERT-base model [[Fine-tuning (definition)|fine-tuned]] on the labels realizes the natural logic causal model on a subset of the examples. For each of the fourteen non-leaf nodes of the natural logic tree, [[geiger2021causal]] align the node with a location in the network and measure the largest set of examples on which the interchange interventions on the network and on the high-level model agree. The measurement requires both ordered pairs of every two examples to agree and at least one pair whose intervention changes the output, so that the aligned variable is used and not merely encoded. Of 1000 sampled examples, Table 1 reports 13 of the fourteen nodes; among the 13 reported nodes, the largest such set is 38.3% for the object noun phrase node, every BERT value is above 5%, and the bidirectional LSTM baseline is at most 2.5%.

```quote
Table 1(a) shows, for each causal model node ${\mathit{N}}$, the maximum size of cliques found among all neural locations. With this stricter impactful criterion (as opposed to simply using intervention success), our results show that, for almost all nodes ${\mathit{N}}$, our target causal model $C_{\emph{NatLog}}^{\mathit{N}}$ is indeed a causal abstraction of BERT on a significant number of examples in our dataset. These subsets are much smaller for the BiLSTM model.
```

## Method

The BERT model is the uncased BERT-base checkpoint with one linear layer on the final hidden state above the [CLS] token; the baseline is a bidirectional LSTM with 256-dimensional token embeddings and 128-dimensional hidden states in each direction. Both are trained on the hardest split of MQNLI, in which the training set is the minimal set that lets a symbolic model solve the dev and test sets, with additional examples that label each non-leaf subphrase pair by the relation the natural logic model assigns to it. The BERT model reaches 88.5% test accuracy and the LSTM 46.3%.

For each node, the paper samples 1000 examples on which the model outputs the correct label and runs all $1000^2$ ordered pairs of base and source inputs through both models, for each of eleven BERT layers and each node-specific set of token positions. Two examples are joined by an edge when both ordered pairs agree, and the reported number is the largest clique with at least one impactful edge. The alignment is chosen from a hand-restricted set of locations: the hidden states above the descendant leaf tokens, the hidden states above the four descendant leaves for phrasal nodes, and, for BERT, the [CLS] and [SEP] positions, among other node-specific positions.

## Remarks

- The result is about a subset of the sampled examples and not about MQNLI as a whole; the paper reports that the abstraction relation holds with full force only on the clique, and that the model does not reach perfect accuracy.
- The comparison with the LSTM is part of the finding: the paper says the subsets are much smaller for the BiLSTM model, which reaches 46.3% test accuracy against BERT's 88.5%.
- The paper also reports that probes find information about the same relations at nearly every location it considers, while the interchange interventions find it at few locations (Section 5.2). That is the paper's argument that probing does not establish causal role; it is not a claim that a probe cannot be informative.
- The training objective is not named in the paper, so this note records no condition on the objective.
