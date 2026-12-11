---
type: result
summary: In GPT-2 small, a circuit of 26 attention heads in seven classes carries out indirect object identification, reaching 87% of the model's logit difference and passing a minimality test.
rigor: empirical
provenance: published
source: "[[wang2023interpretability]]"
locator: "Sections 3 and 4"
assumes: ["[[Indirect object identification task]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Circuits and mechanistic interpretability]]"]
review: draft
---

In GPT-2 small, a decoder-only transformer with 12 layers and 12 heads per layer, a circuit of 26 attention heads carries out most of the [[Indirect object identification task]]. The heads fall into seven classes, and they implement the algorithm in three steps: duplicate-token heads and induction heads mark the repeated subject, S-inhibition heads remove the subject from the attention of the output heads, and name-mover heads copy the remaining name into the output. Negative name-mover heads write in the opposite direction, and backup name-mover heads take over when the name-mover heads are knocked out. Previous-token heads write the information about the preceding token that the induction heads read, and the duplicate-token and induction heads supply the S-inhibition heads with the position of the repeated subject.

Measured by mean logit difference over the task, the circuit reaches 87% of the whole model's performance: it falls short of the model's 3.56 by 0.46, which is 13% of that value. Every node of the circuit has a nonzero minimality score, at least 1% of the whole model's logit difference, so no node is irrelevant. The circuit is faithful, but it is not complete under the strongest test the paper applies: random or class-sized knockouts leave its incompleteness score small, while a greedy search finds sets of its nodes for which the circuit and the whole model still differ, after the knockout, by up to 87% of the original logit difference.

```quote
We discover a circuit of 26 attention heads–1.1% of the total number of (head, token position) pairs–that completes the bulk of this task. The circuit uses 7 categories of heads (see Figure 2) to implement the algorithm. Together, these heads route information between different name tokens, to the end position, and finally to the output. [...] For the circuit $C$ from Figure 2, we find that $|F(M)-F(C)|=0.46$, or only $13\%$ of $F(M)=3.56$. In other words, $C$ achieves $87\%$ of the performance of $M$.
```

## Method

The circuit is found by tracing information backward from the logits with **path patching**. For an attention head and a set of components downstream of it, path patching runs the model on an input from the task, but replaces the activations of the head along the paths from it to those components with those from a counterfactual input from a distribution with three unrelated random names; the effect on the mean logit difference is the direct effect of the head on them. The authors patch the path to the logits, then to the queries of the heads found, then to their values, and characterise each class by its attention patterns, by projections of head outputs onto the unembedding directions of the two names, and by a copy score, the fraction of samples in which the name a head attends to is in the top five logits after applying its output-value matrix.

The function of a circuit is defined by mean ablation: every node outside the circuit is replaced by its mean activation over samples of the same template, from the counterfactual distribution. Faithfulness is the difference between the logit difference of the whole model and that of the circuit. Completeness is tested by knocking out subsets of the circuit and comparing the change in the circuit with the change in the whole model. Minimality is tested by removing one node at a time together with a set of other nodes and measuring how much the circuit's performance recovers. The interventions cover attention heads only, not MLPs, layer normalization or the embedding matrices.

## Remarks

The paper reports that about 1.1% of the (head, token position) pairs are in the circuit, and that the analysis is of GPT-2 small, a model orders of magnitude smaller than state-of-the-art language models; it reports only a preliminary analysis of GPT-2 medium. It says that the heads contributing negatively to the next-token prediction appear, from early results on repeated sequences of random tokens, to occur for tasks beyond IOI, but it does not test the whole circuit on another task, and it says that the role of the MLPs is left open: knocking out each MLP on its own leaves performance good except for the first layer, but knocking out all MLPs after the first layer stops the model from doing the task.

The source uses `S1` and `S2` for the positions of the subject and `p_IOI` and `p_ABC` for its two distributions; this note translates them into the definitions of the task and of the counterfactual distribution.
