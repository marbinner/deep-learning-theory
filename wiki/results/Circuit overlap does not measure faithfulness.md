---
type: result
summary: Circuits found by edge attribution patching overlap hand-found circuits while being less faithful, and across tasks a moderate overlap does not predict faithfulness.
rigor: empirical
provenance: published
source: "[[hanna2024faithfulness]]"
locator: "Abstract and Sections 4.3 and 5"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]", "[[Edge attribution patching (procedure)]]"]
unreported: [initialization]
quantity: ["[[Faithfulness of a circuit]]"]
architectures: ["[[Transformers]]"]
about: ["[[Automated circuit discovery]]"]
review: draft
---

On GPT-2 small, the circuits found by [[Edge attribution patching (procedure)|edge attribution patching]] have high node overlap with the circuits that earlier work found by causal interventions. Their [[Faithfulness of a circuit|faithfulness]] is nevertheless low: on the indirect object identification task, with the logit difference as the metric, the EAP circuits plateau at a faithfulness of 0.6, while the circuits scored by activation patching reach above 0.8. Across pairs of the tasks, faithfulness and node overlap are correlated, but at moderate overlap the one does not predict the other: the Hypernymy and Capital-Country circuits have a node overlap of 0.58, and the Hypernymy circuit reaches a faithfulness of 0.61 on the Capital-Country task while the Capital-Country circuit reaches 0.2 on the Hypernymy task.

```quote
Our experiments demonstrate that circuits found using EAP-IG are more faithful than those found using EAP, even though both have high node overlap with reference circuits found using causal interventions. We conclude more generally that when comparing circuits, measuring overlap is no substitute for measuring faithfulness.
```

## Method

The overlap is the intersection over union of the nodes, or of the edges, of two circuits. For the cross-task comparison the paper uses the six tasks and three variants, Greater-Than (Price), Greater-Than (Sequence) and Country-Capital; each task's circuit is the smallest one that achieves at least 85% faithfulness on its own task, and two overlap measures are computed for every pair: the intersection over union of the nodes and the intersection over union of the edges. Cross-task faithfulness is the faithfulness of the circuit of one task when it is run on another task, normalized by the faithfulness of the other task's own circuit. The correlation between faithfulness and overlap is a Pearson correlation over the task pairs, and the paper also fits a linear regression from each overlap measure to faithfulness.

## Remarks

The circuits compared are those of six simple tasks on GPT-2 small, and the paper says that a circuit is not unique: many circuits can reach a given faithfulness. The paper does not claim that overlap and faithfulness are unrelated; it reports a correlation of 0.86 with node overlap, and its claim is that at moderate overlap the relation does not predict the faithfulness of a circuit on another task. Faithfulness is not completeness: a faithful circuit may still miss a component that inhibits the behaviour.