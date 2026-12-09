---
type: result
summary: On eight few-shot tasks across five language model families, performance stays near chance over orders of magnitude of training compute and then jumps to well above random.
rigor: empirical
provenance: published
source: "[[wei2022emergent]]"
locator: "Section 3 and Figure 2"
about: ["[[Emergent capabilities]]"]
shows: ["[[Emergent capabilities]]"]
uses: ["[[Emergent ability]]", "[[In-context learning (definition)]]"]
unreported: [data, target, objective, algorithm, initialization]
architectures: ["[[Transformers]]"]
review: draft
---

Eight tasks are reported in which a language model, prompted with a few examples, performs at chance over several orders of magnitude of training compute and then rises to well above random at a specific scale. On 3-digit addition and subtraction, GPT-3 is close to zero until $2\cdot 10^{22}$ training FLOPs (13B parameters), and LaMDA close to zero until $10^{23}$ training FLOPs (68B parameters). Similar jumps appear for transliterating from the International Phonetic Alphabet, recovering a word from its scrambled letters, and Persian question answering. TruthfulQA rises above random first for Gopher, at $5\cdot 10^{23}$ training FLOPs (280B parameters). MMLU rises above guessing for GPT-3, Gopher and Chinchilla at $3\text{–}5\cdot 10^{23}$ training FLOPs (70B–280B parameters). Word in Context rises above random when PaLM reaches $2.5\cdot 10^{24}$ training FLOPs (540B parameters). The curves are collected in Figure 2 of [[wei2022emergent]], which takes them from the work each panel names.

```quote
The ability to perform a task via few-shot prompting is emergent when a model has random performance until a certain scale, after which performance increases to well-above random.
Figure 2 shows eight such emergent abilities spanning five language model families from various work.
GPT-3 and LaMDA (Thoppilan et al., 2022) have close-to-zero performance for several orders of magnitude of training compute, before performance jumps to sharply above random at $2\cdot 10^{22}$ training FLOPs (13B parameters) for GPT-3, and $10^{23}$ training FLOPs (68B parameters) for LaMDA.
```

## Method

Empirical. [[wei2022emergent]] collect the eight scaling curves from the sources each panel of Figure 2 names — BIG-Bench for A–D, Lin et al. (2021) and Rae et al. (2021) for TruthfulQA, Patel & Pavlick (2022) for grounded conceptual mappings, Hendrycks et al. (2021a), Rae et al. (2021) and Hoffmann et al. (2022) for MMLU, and Brown et al. (2020), Hoffmann et al. (2022) and Chowdhery et al. (2022) for Word in Context — and plot each task's downstream metric against training FLOPs; the same curves against parameter count are Figure 11.

## Remarks

- The jump is reported for exact match on the arithmetic tasks; the authors note elsewhere that on three generative BIG-Bench tasks the emergent behaviour appears under every BIG-Bench metric, not only exact match (Appendix A.2 of [[wei2022emergent]]).
- [[schaeffer2023emergent]] re-examine the arithmetic claim: with more test data, every model in the InstructGPT/GPT-3 family has above-chance accuracy on 4-digit addition, so the near-zero plateau is at least partly a limit of how finely the smaller models were measured.
- The scale of the jump is family-specific: the same task can emerge at different scales for different families, and PaLM 62B shows emergence on fourteen BIG-Bench tasks where GPT-3 175B and LaMDA 137B do not, despite being smaller and trained on less compute ([[wei2022emergent]], Section 5.2 and Appendix F).