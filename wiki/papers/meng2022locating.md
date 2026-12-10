---
type: paper
title: "Locating and Editing Factual Associations in GPT"
authors: [Kevin Meng, David Bau, Alex Andonian, Yonatan Belinkov]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2202.05262"
summary: Uses causal tracing to localize factual recall in GPT to mid-layer MLP modules at the last subject token, and introduces rank-one model editing (ROME) to insert a single counterfactual association.
review: draft
---

## What it shows

- Defines **causal tracing**, a causal mediation analysis that runs a model on a clean prompt, on a prompt whose subject embeddings are corrupted with Gaussian noise, and on a corrupted prompt with one hidden state restored, and measures the average indirect effect of each state on the probability of the correct object.
- On 1,000 factual prompts known by GPT-2 XL, and also on GPT-J and GPT-NeoX, finds an early site of strongly causal states in middle-layer MLP modules at the last subject token, and a late site in the last layers at the final token where attention dominates.
- Proposes the **localized factual association hypothesis**: each mid-layer MLP module accepts an input that encodes a subject and produces an output that recalls memorized properties of it, and attention at higher layers copies the summed information to the final token.
- Introduces **rank-one model editing (ROME)**, which treats the projection matrix of an MLP as a linear associative memory, chooses a key from the subject representation and a value by optimization, and inserts the pair with a closed-form rank-one update of the matrix.
- On the zsRE task and on the new CounterFact dataset, reports that ROME reaches high efficacy, paraphrase and neighborhood scores at once, whereas fine-tuning, constrained fine-tuning, knowledge-neuron editing and hypernetwork editors fail on generalization or on specificity.
- Reports that editing is most successful at the last subject token and at middle layers, and that editing the late attention modules leads to regurgitation rather than generalization.

## Limits

ROME edits one fact at a time. The associations it edits are directional, so a fact and its converse need two edits. The paper studies only factual associations of the form (subject, relation, object), not logical, spatial or numerical knowledge, and it reports that an edited model will guess plausible new facts that may be false. It does not show that a fact is stored in only one layer, and later work finds that causal tracing does not predict which layer is best to edit ([[hase2023does]]).
