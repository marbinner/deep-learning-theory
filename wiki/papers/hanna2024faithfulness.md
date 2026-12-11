---
type: paper
title: "Have Faith in Faithfulness: Going Beyond Circuit Overlap When Finding Model Mechanisms"
authors: [Michael Hanna, Sandro Pezzelle, Yonatan Belinkov]
year: 2024
venue: "COLM 2024"
arxiv: "2403.17806"
summary: Defines the faithfulness of a circuit, introduces edge attribution patching with integrated gradients, and finds that circuits that overlap hand-found ones can still be unfaithful.
review: draft
---

## What it shows

- Defines a circuit as a subgraph of a transformer language model's computational graph, whose nodes are attention heads and MLPs, and defines a circuit as **faithful** to a task if ablating every edge outside the circuit, replacing it by its activation on a corrupted input, leaves the model's task performance unchanged.
- Introduces **edge attribution patching with integrated gradients** (EAP-IG), which replaces the single gradient at the clean activation by the average of the gradients along the straight line from the corrupted to the clean input embeddings, with $m = 5$ steps.
- Compares the faithfulness of circuits found by EAP, EAP-IG and activation patching on six tasks on GPT-2 small: IOI, Gender-Bias, Greater-Than, Capital-Country, subject-verb agreement and Hypernymy.
- Finds that EAP-IG circuits are more faithful than EAP circuits on many tasks, with the largest gaps on subject-verb agreement and Hypernymy, while circuits based on activation patching scores still outperform both on IOI and Gender-Bias.
- Finds that circuits found by EAP have high node overlap with hand-found circuits yet are less faithful than circuits found by EAP-IG, and that across tasks a moderate overlap does not predict cross-task faithfulness. The paper concludes that measuring overlap is no substitute for measuring faithfulness.

## Limits

The main experiments are on GPT-2 small and six simple tasks; Appendix K repeats them on GPT-2 XL (1.5B parameters) and Pythia-2.8B. The paper does not compare with the contemporaneous AtP* and with the method of Ferrando and Voita, for want of a public implementation. Faithfulness is not completeness: a faithful circuit may still miss components that inhibit performance. The reference circuits found by activation patching are themselves imperfect.
