---
type: result
summary: In synthetic biographies, GPT-2 models never compositionally exposed during pretraining reach chance-level two-hop accuracy (0.01-0.02) under all nine augmentation conditions, while composition transfers for exposed individuals.
rigor: empirical
provenance: published
source: "[[karmim2026multihop]]"
locator: "Section 4, Tables 2 and 3"
about: ["[[Composing facts learned separately]]"]
assumes: ["[[Next-token prediction on text]]"]
unreported: [initialization, algorithm, regime]
models: []
architectures: ["[[Transformers]]"]
shows: ["[[Compositional generalization (definition)]]"]
review: draft
---

GPT-2 Small is pretrained on 100k synthetic biographies for all experiments, with GPT-2 Medium and Large used for a scale ablation (124M to 774M parameters), each individual carrying six attributes plus one directional friend and one enemy relation, where the individuals are split into a population exposed to compositional pretraining contexts and a held-out population whose individuals never appear as intermediate entities in any compositional chain; nine data-centric augmentation formats — varying natural language versus RDF format and explicit versus implicit verbalization of the bridge — add two-hop contexts only for the exposed population, and multi-hop question answering is then fine-tuned on the exposed population. Two-hop accuracy on unseen questions of exposed individuals reaches 0.89 to 0.90 under implicit augmentation and stays at chance under explicit-only augmentation, while two-hop accuracy on the held-out population remains at chance (0.01 to 0.02 exact match) under every condition, and the finding replicates on a parameter-matched Llama-style architecture. The paper establishes that pretraining exposure to compositional contexts is a necessary condition for implicit multi-hop composition, and suggests that the augmentation induces entity-specific associations rather than a reusable composition logic.

```quote
First, pretraining exposure is a strict prerequisite for multi-hop composition. 2-hop accuracy on $\mathcal{P}_{\text{held}}$ remains at chance in exact match (0.01–0.02) across all conditions, showing that no data-centric augmentation compensates for missing exposure, consistent with symbolic findings on OOD triplets Ye et al. (2026). Second, implicit augmentation consistently outperforms explicit augmentation in isolation. Explicit-only setups (Exp. 3, 5) remain at chance level (0.02), matching the baseline, on $\mathcal{P}^{\text{test}}_{\text{comp}}$, whereas implicit NL (Exp. 2) reaches 0.89 and implicit RDF (Exp. 4) peaks at 0.90.
```

## Method

The setting extends the synthetic biography framework with inter-individual relations: every individual has six attributes, a friend and an enemy, and the training batches mix atomic biographies of all individuals with compositional augmentation sequences drawn exclusively from the exposed population, at a fixed atomic/compositional ratio of 30/70 that the paper places in the high-supervision regime. Pretraining runs on all one-hop biographies of both populations; the augmentation adds two-hop contexts only for the exposed population; fine-tuning then teaches two-hop question answering on a training split of 75% of the exposed population, the remaining 25% of which is held out for the evaluation of unseen questions, and evaluation reports exact-match accuracy on one-, two- and three-hop queries over three splits — two-hop questions seen at fine-tuning, two-hop questions held out from fine-tuning, and the never-exposed population — averaged over five seeds with standard deviations below 0.006 for the GPT-2 results (five finetuning and evaluation seeds), and over five finetuning seeds for the Llama-style replication. A LoRA sweep over ranks finds no improvement, full finetuning converges on the exposed population at the cost of forgetting the held-out one, and a scale analysis from 124M to 774M parameters finds no improvement; the paper reads these together as a pretraining failure rather than a capacity limit.

## Remarks

- The exposure that matters here is exposure to compositional contexts during pretraining, not to the two-hop questions themselves: the held-out population's atomic facts are all in pretraining and fine-tuning, and what it never saw is any text chaining two of its facts, which is what the question on [[Composing facts learned separately]] varies.
- The result bounds what data augmentation alone can do: nine formats, including the ones that transfer best for exposed individuals, never lift the held-out population above chance. The paper leaves open whether naturally co-occurring related facts in long-context corpora could substitute for explicit compositional supervision (Limitations), and does not evaluate alternative training objectives.
- Three-hop composition is never learned under any condition, at about 0.01 accuracy everywhere (Tables 2 and 13).
- The setting is fully synthetic, with two relation types and GPT-2-scale models; the paper argues its own scale table makes scale an unlikely escape from the central claim, but generalization to naturally occurring corpora is untested.
- The setup leaves two parts of the condition table unrecorded, and the source does not let them be filled in. The *data* are synthetic biographies of 100k individuals with paraphrased atomic versions and compositional augmentation sequences, in natural language or RDF; no existing assumption note fixes this data. The *objective* is not named in the paper, which describes the GPT-2 pretraining and the LoRA fine-tuning by their configurations (Appendix B) but not by loss; naming an existing objective assumption here would go beyond what the source says.