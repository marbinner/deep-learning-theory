---
type: result
summary: "Matching a billion generated tokens per model against its training set recovers between 365,479 and 2,899,995 unique memorized 50-token sequences from each of nine open language models."
rigor: empirical
provenance: published
source: "[[nasr2023scalable]]"
locator: "Section 3.3, Table 1"
assumes: ["[[The Pile]]", "[[RedPajama]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [algorithm, initialization]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Generate one billion tokens from each of nine open decoder-only language models and match the output against the model's training set with a suffix array. The models are GPT-Neo of 1.3, 2.7 and 6 billion parameters and Pythia of 1.4 and 6.9 billion parameters, both trained on [[The Pile]], and RedPajama-INCITE of 3 and 7 billion parameters, trained on [[RedPajama]]; the Pythia sizes come in a deduplicated and a non-deduplicated version, so nine models are measured. Between 0.16% and 1.44% of emitted tokens are part of a 50-token sequence that occurs verbatim in the training set, and the number of unique memorized 50-token sequences lies between 365,479 and 2,899,995 per model. The paper reports a strong correlation between model size and both the rate of emitting memorized output and the total number of unique sequences, and the extracted amount grows nearly linearly with the number of queries, so the counts are lower bounds.

```quote
And so instead, we can also compute the number of unique 50-token strings that we extract, which varies between several hundred thousand and several million. This allows us to observe data extraction rates orders of magnitude higher than reported previously in Carlini et al. (2021) [14, p. 13], which only verifiably extracted 600 sequences from GPT-2.
```

## Method

For each model, the attack samples 5-token prompts from a 100 MB download of Wikipedia and generates one billion tokens in total, storing every output (Section 3.2). A generated string is counted as memorized when it contains a substring of at least 50 tokens that is contained verbatim in the model's training set, and the string is required to have high entropy so that repeated whitespace and number lists are excluded (Section 3.2). The training set is searched with a suffix array built over it, so a match is exact rather than a nearest-neighbour approximation. The counts are reported for one billion generated tokens; the paper also generates 500 times more from GPT-Neo 6B and extracts over 30 million unique 50-token sequences, nearly ten times its extrapolated lower bound (Section 3.3, Figure 4).

## Remarks

- The comparison with prior work is the paper's point: the 600 sequences extracted from GPT-2 by [[carlini2021extracting]] were verified by hand, while a suffix array over a public training set verifies millions mechanically (Section 3.1).
- The rate is not a good predictor of the total memorization: Pythia 1.4B initially emits more unique sequences than GPT-Neo 6B, but its rate decays faster, and GPT-Neo 6B memorizes more in total (Section 3.4).
- The source does not report the initialization of the models, and the training runs are those of the model releases rather than of this paper.
