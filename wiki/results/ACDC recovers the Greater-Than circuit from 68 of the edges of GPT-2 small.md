---
type: result
summary: On the Greater-Than task in GPT-2 small, ACDC selects 68 of the 32,000 edges of the model, all of which earlier work had found by hand, and recovers all five component types of the circuit.
rigor: empirical
provenance: published
source: "[[conmy2023towards]]"
locator: "Abstract, and Appendix G"
assumes: ["[[Clean and corrupted prompt pairs]]", "[[Causal language modeling on natural text]]", "[[Automatic Circuit DisCovery (procedure)]]"]
unreported: [initialization]
architectures: ["[[Transformers]]"]
about: ["[[Automated circuit discovery]]"]
review: draft
---

In GPT-2 small, on the Greater-Than task, ACDC selects 68 of the 32,000 edges of the model's computational graph, and every one of them is an edge that earlier work had found by hand. The circuit it returns contains all five of the component types of the hand-found circuit. The threshold of the procedure sets how many edges it keeps, and the paper reports this result as the case in which the automated search reproduced a circuit that had been found by hand.

```quote
For example, the ACDC algorithm rediscovered 5/5 of the component types in a circuit in GPT-2 Small that computes the Greater-Than operation. ACDC selected 68 of the 32,000 edges in GPT-2 Small, all of which were manually found by previous work.
```

## Method

The Greater-Than task is the one of the earlier work that found the circuit by hand: prompts of the form "The war lasted from 1517 to 15", completed by a two-digit year later than the one named, with the difference in probability between the later and the earlier years as the metric. The paper uses a random sample of 100 prompts from that earlier work's dataset, and its ground-truth circuit is the one of the earlier work, extended to join the members of each pair of groups and to include the query, key and value connections between heads; in the paper's implementation it has 262 edges. The computational graph is the one that the paper uses for GPT-2 small, with attention heads and MLPs as nodes. The run that recovers the result of the abstract uses the probability difference and a threshold of 0.01585.

## Remarks

The comparison is with an account that was itself found by hand and that the paper says is likely to contain extraneous edges and to miss important ones, so the agreement does not show that the circuit is exactly the one the model uses. The paper also reports that ACDC fails on the two tracr tasks when the corrupted activations are used, and recovers them when the activations are patched with zeros, so the result is not robust across the corrupted distribution. The experiment is on one task of GPT-2 small.