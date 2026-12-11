---
type: result
summary: On indirect object identification in GPT-2 small, corrupting the second subject occurrence misses at least two name-mover heads under every method and metric, while corrupting the first and the indirect object finds all three in most cases.
rigor: empirical
provenance: published
source: "[[zhang2024best]]"
locator: "Appendix F, Which tokens to corrupt matters"
assumes: ["[[Indirect object identification task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[indirect object identification task|indirect object identification]] in GPT-2 small, the heads that activation patching finds depend on which tokens are corrupted. When the second occurrence of the subject is corrupted, by replacement or by noise, the localization misses at least two of the three name-mover heads 9.6, 9.9 and 10.0, under every combination of corruption method and metric. When the first occurrence of the subject and the indirect object are corrupted instead, and the second occurrence is left as it is, most combinations of method and metric find all three name-mover heads, and logit difference and KL divergence find the negative name-mover heads as well. No other heads, including the S-inhibition heads, are found by the second approach.

```quote
Previously in our STR experiments in section 3 and section 4, the S2 token was corrupted by exchanging with IO. Similarly, in GN, we add noise to the token embedding of S2. We notice that the localization results from this approach miss at least $2$ out of the $3$ Name Mover (NM) Heads (Table 1); they directly contribute to the logit of IO as found by Wang et al. (2023). In particular, all combinations of metric and method would miss out on 9.6 and 10.0 (Table 5). We show that by varying exactly which tokens to corrupt, the NMs can be discovered, too
```

## Method

The experiment patches the output of each attention head of GPT-2 small on 500 sentences from the task, and detects a head when its patching effect is two standard deviations from the mean. In the first setting the second occurrence of the subject is replaced by the indirect object, or its embedding is noised. In the second setting the first occurrence of the subject and the indirect object are replaced by two unrelated random names, or their embeddings are noised, and the second occurrence of the subject is unchanged. The patching effects are measured by probability, logit difference and KL divergence, and the detections are compared with the head classes of the circuit that earlier work found by hand.

## Remarks

The paper's explanation is that corrupting different tokens traces different information through the model: replacing the second occurrence of the subject by the indirect object traces the value or the position of the indirect object, while changing the values of the first occurrence and the indirect object while fixing their positions highlights where the model processes those values. The finding is a property of the intervention and not of the model, and it is why the paper recommends trying several choices of tokens to corrupt. The second setting finds the name-mover heads but not the S-inhibition heads, so neither choice alone finds every class of the circuit.
