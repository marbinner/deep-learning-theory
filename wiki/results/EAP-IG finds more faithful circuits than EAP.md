---
type: result
summary: On six tasks in GPT-2 small, the circuits found by edge attribution patching with integrated gradients and scored with the task metric are at least as faithful as those found by edge attribution patching.
rigor: empirical
provenance: published
source: "[[hanna2024faithfulness]]"
locator: "Section 4.3 and Figure 3"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]", "[[Edge attribution patching with integrated gradients (procedure)]]"]
unreported: [initialization]
quantity: ["[[Faithfulness of a circuit]]"]
architectures: ["[[Transformers]]"]
about: ["[[Automated circuit discovery]]"]
review: draft
---

On six tasks in GPT-2 small — indirect object identification, Gender-Bias, Greater-Than, Capital-Country, subject-verb agreement and Hypernymy — each edge is scored by [[Edge attribution patching with integrated gradients (procedure)|EAP-IG]], a circuit is selected by a greedy search over the absolute scores for sizes from 30 to 1000 edges, and up to 2000 where no circuit is faithful at 1000, and its [[Faithfulness of a circuit|faithfulness]] is measured. Circuits found by EAP-IG and scored with the task metric are at least as faithful as circuits found by [[Edge attribution patching (procedure)|EAP]] on every task: "the faithfulness of circuits found with EAP-IG using the task metric still matches or surpasses that of EAP circuits". The gap is large on subject-verb agreement, where EAP's circuit is completely unfaithful until 1000 edges and is pruned to nothing at 100 and 200, and on Hypernymy, where EAP's circuit is still only halfway to faithfulness at 2000 edges while the EAP-IG circuit scored with the KL divergence is fully faithful. Neither EAP nor EAP-IG, scored with the task metric, matches activation patching on IOI, where activation patching reaches a faithfulness above 0.8 while both plateau at 0.6; the paper says that this holds with the logit difference and not with the KL divergence. Circuits whose edges are scored by activation patching, which both methods approximate, are still more faithful than either on IOI and on Gender-Bias, where the deficit of both is smaller and confined to circuits of 500 edges or fewer, and where they still reach a faithfulness above 0.8.

```quote
Faithfulness of circuits found via scores from EAP, EAP-IG, and activation patching; values near 1.0 are better. EAP-IG circuits’ faithfulness equals or surpasses EAP circuits’.
```

## Method

The six tasks are pairs of clean and corrupted prompts from earlier work, each with the metric that earlier work used: the logit difference for IOI, Gender-Bias and Capital-Country, the probability difference for Greater-Than, subject-verb agreement and Hypernymy. Every edge of the computational graph of GPT-2 small is scored by EAP-IG with $J = 5$ steps, and the circuit of $n$ edges is chosen greedily: starting from the logits, each step adds the edge with the largest absolute score among those whose child is already in the circuit, together with its parent, and the circuit is then pruned of nodes with no parents or no children; the paper also compares this with the naive rule that takes the $n$ edges of largest absolute score, which frequently returns circuits with parent- or childless nodes (Section 4.2, Appendix E). Faithfulness is the normalized score of [[Faithfulness of a circuit]]: the circuit's task performance with every edge outside it replaced by its corrupted activation, divided by the whole model's performance range between the clean and the corrupted inputs. The paper also scores the edges with activation patching itself, which is the quantity that EAP and EAP-IG approximate, and compares the three.

## Remarks

The paper stops at six tasks that are feasible for GPT-2 small, and uses a greedy search because it finds more faithful circuits than taking the top $n$ edges by score. The claim that EAP-IG is at least as faithful as EAP is the paper's own, and the paper states it of the circuits scored with the task metric, at the end of Section 4.3. Circuits found by activation patching are imperfect too, since they score each edge independently, so the comparison with them is a comparison between procedures, not with a ground truth. Faithfulness is not completeness, and the paper says that a circuit may be faithful while missing components that inhibit performance. The paper does not compare with AtP* or with the method of Ferrando and Voita, for want of a public implementation.
