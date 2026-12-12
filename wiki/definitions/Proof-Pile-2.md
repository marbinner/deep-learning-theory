---
type: definition
kind: object
family: dataset
aliases: [Proof Pile 2]
summary: "Proof-Pile-2: the 55-billion-token corpus of mathematical text and code — web pages, ArXiv papers and mathematical source code — that EleutherAI released with the Llemma models."
axis: data
source: "[[azerbayev2023llemma]]"
locator: "Section 2.1; Table 8; Appendix B; Appendix E"
modality: [text, code]
task: "Language modeling: the documents of the corpus are the inputs, with no labels of their own (Appendix E); it was created for the training or finetuning of domain-specific language models for general mathematics tasks, and was used to continue pretraining the Llemma models on it."
examples:
classes:
input-size: "Text-only documents of varying length; the corpus is sized in tokens — 55B in all, of which the ArXiv subset is 29B, the web subset 15B and the code subset 11B (Section 2.1, Table 8) — and the paper gives no fixed size for one document."
synthetic: no
built-from: ["[[OpenWebMath]]", "[[RedPajama]]", "[[The Stack]]"]
review: draft
---

**Proof-Pile-2** is the 55-billion-token corpus of mathematical text and code that the authors of [[azerbayev2023llemma]] assembled and released with the Llemma models, on Hugging Face as [EleutherAI/proof-pile-2](https://huggingface.co/datasets/EleutherAI/proof-pile-2): scientific papers, web data containing mathematics and mathematical code, with a knowledge cutoff of April 2023 except for the Lean proofsteps subset (Section 2.1). Its three large parts are the ArXiv subset of [[RedPajama]], 29B tokens of scientific papers; the web subset [[OpenWebMath]], 15B tokens of Common Crawl pages filtered for mathematical content; and the 11B-token AlgebraicStack, mathematical source code in 17 languages drawn from [[The Stack]], from public GitHub repositories — collected with a cutoff date of April 1, 2023 — and from proofstep data — (tactic state, next tactic) pairs extracted from Mathlib 4 for Lean, and proofs from the Archive of Formal Proofs and the Isabelle Standard Library for Isabelle (Section 2.1, Appendix B; Table 8 gives the token count of every part, and the three parts sum to the total). The instances are text-only documents with no labels, released as train, validation and test splits (Appendix E). The authors filtered the dataset with the intent of creating a model useful for mathematical tasks with solely English text (Appendix E); the explicit language filter the paper describes is on the Tex documents of the code subset, which keeps only documents identified as English by a langid classifier (Appendix B.1.4).

```quote
We form the $\mathsf{Proof}$-$\mathsf{Pile}$-$\mathsf{2}$, a 55B-token mixture of scientific papers, web data containing mathematics, and mathematical code. [...] We do not relicense the dataset’s components, and do not impose our own use restrictions.
```

## Remarks

- The corpus states its size in tokens and no number of documents: the datasheet answers the question "How many instances are there in total?" with "We detail fine-grained token counts elsewhere in this paper" (Appendix E), so `examples` is empty. The token counts of the parts (29B, 15B, 11B) sum to the 55B total.
- The `modality` names `text` and `code` because the corpus holds both: the code subset is source code, and the web and paper subsets are text. The paper describes no language filter on the corpus as a whole; the authors' stated intent is a model useful for mathematical tasks with solely English text (Appendix E), and the one explicit language filter, a langid classifier, applies to the Tex documents of the code subset (Appendix B.1.4).
- The Lean proofsteps subset is the exception to the April 2023 cutoff: it is extracted from Mathlib 4 at commit c779bd5, created on August 20th 2023 (Appendix B.1.2).
- `built-from` names the three components that have entries of their own — [[OpenWebMath]], [[RedPajama]] and [[The Stack]] — and no others: the code subset is also drawn from public GitHub repositories (collected with a cutoff date of April 1, 2023, Section 2.1) and from formal proofstep data — (tactic state, next tactic) pairs extracted from Mathlib 4 at commit c779bd5, and Isabelle proofs from the Archive of Formal Proofs and the Isabelle Standard Library, scraped with PISA (Appendix B.1) — and none of those four sources has an entry or a planned page, so they cannot be linked (Sections 2.1, Appendix B).
- The `synthetic: no` follows from what the paper names as the sources: the Collection section says data was "largely sourced from existing public subsets, such as the RedPajama dataset, OpenWebMath dataset, and via filtering the Stack", and "some data was collected using the Github API" (Appendix E); every source it names is collected, and it reports no generated data.
- The licence is not one for the whole corpus: the authors relicense none of the components and impose no use restrictions of their own (Appendix E; the card of the repository says the same). The dataset family has no property for a licence, so it is left to this note. The definitions of the components record their own licences: [[OpenWebMath]] under the ODC-By 1.0 licence ([[paster2023openwebmath]], Appendix E).
- The [card of the repository](https://huggingface.co/datasets/EleutherAI/proof-pile-2) records two versions: v1.0.0 is the data used to train the Llemma models and uses a development version of OpenWebMath; v1.1.0 replaces it with the version published at open-web-math/open-web-math, whose slightly improved filtering removes very short documents. The numbers above are those of the paper, which describes the data the Llemma models were trained on.
- The corpus has no paper of its own: the Llemma report describes it, and the citation section of the repository's card says to cite that report for the entire corpus.
- The corpus is not to be confused with ProofPile, the earlier dataset of mathematical text described in [[paster2023openwebmath]] (Section 2.1) under the name Proof-Pile; this wiki holds no note for it.
