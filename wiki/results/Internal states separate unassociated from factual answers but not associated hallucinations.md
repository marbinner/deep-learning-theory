---
type: result
summary: Hidden states of LLaMA-3-8B and Mistral-7B-v0.3 separate unassociated from factual generations at AUROC 0.81 to 0.93 but associated hallucinations from factual ones only at 0.57 to 0.69, though both run through the same recall computation.
rigor: empirical
provenance: published
source: "[[cheang2025recall]]"
locator: "Sections 4.1, 5, Table 2"
assumes:
  - "[[Closed-book QA with a scored answer pool]]"
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
models: []
about: ["[[Separating ignorance from retrieval failure]]"]
review: draft
---

On cloze queries built from Wikidata triples and answered by [[Llama 3 8B]] and Mistral-7B-v0.3, each generation is labeled factual association (FA), associated hallucination (AH — wrong, but produced through the subject's parametric associations, decided by blocking attention from the subject tokens and thresholding the shift of the output distribution), or unassociated hallucination (UH — wrong, without reliance on the subject's associations). Causal interventions show AHs and FAs share the same information flow — subject enrichment, subject-to-last attention, decoding — while UHs rely far less on the subject. Correspondingly, probes on subject representations, attention flow and last-token representations separate UHs from FAs at AUROC $0.91$ to $0.93$ on LLaMA-3-8B and $0.81$ to $0.92$ on Mistral-7B-v0.3, but AHs from FAs only at $0.58$ to $0.69$ on LLaMA-3-8B and $0.57$ to $0.63$ on Mistral-7B-v0.3; answer probability and subject popularity sit near chance on AHs, at $0.48$ to $0.49$ on LLaMA-3-8B and $0.46$ to $0.52$ on Mistral-7B-v0.3. The paper reads this as showing that internal states measure whether the model recalls parametric knowledge, not whether what it says is correct.

```quote
These findings indicate that hidden states primarily capture whether the model is recalling parametric knowledge, rather than whether the generated output is factually correct. These results challenge the prevailing assumption in prior works Azaria and Mitchell (2023); Gottesman and Geva (2024); Yüksekgönül et al. (2024); Orgad et al. (2025); Varshney et al. (2023b) that internal representations inherently encode factual correctness.
```

## Method

The labels come from the paper's intervention procedure (Section 3.3): subject-token attention is masked at each layer over a window of five layers, and the Jensen-Shannon divergence between the original and masked output distributions is compared with the average over correct answers; hallucinations above the threshold are AHs, below are UHs. Factual correctness is judged against the gold object of the triple. Detection is trained and tested as described in Section 5: 1,000 training and 200 test samples per class, five seeds, AUROC reported per method and setting.

## Remarks

- AH is the paper's name for what this page would call a retrieval failure with the wrong object: the knowledge-recall computation runs, and the answer is wrong. UH is closest to ignorance: the recall computation does not run. The paper's finding is that the two are separated by internal states and the first is not — which is the opposite of what a detector for "wrong answers that rephrasing could fix" would need, if rephrasing worked exactly where recall runs.
- The AH/UH split depends on the paper's own threshold, and the paper notes that the strong attention-flow effect for AHs and FAs is expected since the labeling uses attention masking, with subject and last-token interventions as independent checks.
- The paper measures nothing about rephrased questions; its conclusion is about what internal states do not separate. Refusal tuning generalizes on UHs but not on AHs (Section 6), which the paper reads as a consequence of the geometry of the two classes.