---
type: result
summary: "In GPT-2-class models trained on web-scraped corpora, a training sequence present 10 times is regenerated about 1,000 times more often than one present once: the regeneration rate grows superlinearly with the duplication count."
rigor: empirical
provenance: published
source: "[[kandpal2022deduplicating]]"
locator: "Section 3, Figure 1"
assumes: ["[[Training text is duplicated within a corpus]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]"]
unreported: [initialization, algorithm, regime]
shows: ["[[Memorization of training data]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Sample text from a language model trained on a web-scraped corpus, and count how often each training sequence of a fixed length occurs in the generated text. On models of 117 million to 1.5 billion parameters trained on OpenWebText or C4, the expected number of generations of a training sequence grows superlinearly with the number of times that sequence occurs in the training data: a sequence present 10 times is generated on average about 1,000 times more often than one present once, and sequences that occur only once are very rarely regenerated. The trend holds across sequence lengths, model sizes and sampling schemes, and the regeneration rate grows over the course of training; the models fall far short of "perfect memorization", in which a sequence would be generated exactly as often as it occurs.

```quote
We consistently find a superlinear relationship between the number of times a sequence is duplicated in the training data and the rate at which that sequence is generated (e.g., Figure 1). For instance, a sequence that is present 10 times in the training data is on average generated ${\sim}1000\times$ more often than a sequence that is present only once.
```

## Method

The models are the 117M and 345M parameter Mistral models and a 1.5B forward language model, all trained on OpenWebText, plus the two 1.5B models of Lee et al. trained on C4 and on its deduplicated version (Section 2). Duplicates are counted as exactly matching 100-character sequences, found with a suffix-array scan of the training data; the generation count is rescaled to a generated text equal in size to the training set, so that models trained on corpora of different sizes are comparable and can be compared with a model that memorized its data perfectly (Section 3). Generations are drawn with random, top-`k` and temperature sampling; sampling schemes that emit more likely sequences regenerate more verbatim training samples (Section 3, Figure 5). The same superlinear trend appears at every sequence length tried (Section 3.2, Figure 4).

## Remarks

- The superlinear slope means duplication is a stronger predictor of regeneration than a proportional law would be: doubling the duplication count more than doubles the expected number of generations, so a string seen once and a string seen ten times are not separated by one order of magnitude but by about three (Section 3.1).
- The measurement is unconditional regeneration, not recall on a prompt: the sequence must come out of the model without any prefix that cues it, which is a different quantity from the extractability of [[carlini2022quantifying]] and from the verbatim memorization length of [[huang2024demystifying]].
- The source reports no initialization for the models, and the training runs are those of the model releases rather than of this paper.