---
type: result
summary: In attention-based neural machine translation with byte-pair encoding, tying the decoder's two embeddings, or all three of encoder and decoder, cuts the parameter count by about 28 and 52 per cent at close to the baseline BLEU.
rigor: empirical
provenance: published
source: "[[press2017using]]"
locator: "Section 4.3 and Table 8"
assumes: ["[[Input embedding tied to the output classifier]]"]
architectures: ["[[Recurrent networks]]"]
unreported: [target, initialization, objective, regime]
review: draft
---

In the attention-based encoder-decoder models of the source, tying the input and the output embedding of the decoder lowers the number of parameters from 168M to 122M on English-French and from 165M to 119M on English-German, at test BLEU scores close to the untied baselines: 33.26 against 33.13 and 16.54 against 16.79. Tying all three, the input embedding of the decoder, the output embedding of the decoder and the input embedding of the encoder over the union of the two vocabularies, lowers them further to 80M and 79M, at 33.46 and 17.15.

```quote
Tab. 8 shows that even though the weight tied models have about 28% fewer parameters than the baseline models, their performance is similar. This is also the case for the three-way weight tied models, even though they have about 52% fewer parameters than their untied counterparts.
```

## Method

The source trains the encoder-decoder of the DL4MT tutorial on the parallel corpora of ACL WMT 2014 for English-French and of the WMT 2015 translation task for English-German, with byte-pair encoding learned on the union of the two vocabularies with 89,500 merge operations, a hidden layer of 1000 and embedding layers of size 500, trained with Adadelta for 300K updates, and reports the number of parameters and the BLEU score of the validation and the test set.

## Remarks

- The differences in BLEU between the tied, the three-way tied and the untied model go in both directions and are of the order of a few tenths of a point. The source reports one BLEU per model and no variation across runs, so the size of the difference between two runs of the same model is not in the paper.
- The three-way tying needs one vocabulary for both languages, which is available here because up to 90 per cent (85 per cent for German) of the byte-pair subwords of the two languages are shared, and it is a tying across the encoder and the decoder, not only across the two ends of the decoder.
- The result is one implementation on two language pairs at one configuration, and the models are the recurrent encoder-decoders of that implementation. The source's language-modelling experiments are in [[Tying the input and output embeddings lowers the perplexity of recurrent language models]]; this note's claim is only about the translation results.
- The saving is in the parameters of the embedding matrix, and the source does not measure whether the tied model reaches the same quality at a larger width, where the two parameter counts would be equal.