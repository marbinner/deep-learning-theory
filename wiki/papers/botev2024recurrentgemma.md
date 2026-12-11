---
type: paper
title: "RecurrentGemma: Moving Past Transformers for Efficient Open Language Models"
authors: [Aleksandar Botev, Soham De, Samuel L Smith, Anushan Fernando, George-Cristian Muraru, Ruba Haroun, Leonard Berrada, Razvan Pascanu, Pier Giuseppe Sessa, Robert Dadashi, Léonard Hussenot, Johan Ferret, Sertan Girgin, Olivier Bachem, Alek Andreev, Kathleen Kenealy, Thomas Mesnard, Cassidy Hardin, Surya Bhupatiraju, Shreya Pathak, Laurent Sifre, Morgane Rivière, Mihir Sanjay Kale, Juliette Love, Pouya Tafti, Armand Joulin, Noah Fiedel, Evan Senter, Yutian Chen, Srivatsan Srinivasan, Guillaume Desjardins, David Budden, Arnaud Doucet, Sharad Vikram, Adam Paszke, Trevor Gale, Sebastian Borgeaud, Charlie Chen, Andy Brock, Antonia Paterson, Jenny Brennan, Meg Risdal, Raj Gundluru, Nesh Devanathan, Paul Mooney, Nilay Chauhan, Phil Culliton, Luiz Gustavo Martins, Elisa Bandy, David Huntsperger, Glenn Cameron, Arthur Zucker, Tris Warkentin, Ludovic Peran, Minh Giang, Zoubin Ghahramani, Clément Farabet, Koray Kavukcuoglu, Demis Hassabis, Raia Hadsell, Yee Whye Teh, Nando de Frietas]
year: 2024
venue: "arXiv preprint"
arxiv: "2404.07839"
summary: The technical report of RecurrentGemma, a family of open language models built on the Griffin architecture of linear recurrences and local attention, in 2B and 9B sizes and pretrained on 2T tokens.
review: draft
---

## What it shows

- RecurrentGemma is a family of open language models that uses the Griffin architecture: linear recurrences mixed with local attention, with a fixed-size state that does not grow with the sequence (Abstract; Section 1).
- Two sizes are released, with 2B and 9B parameters, both pretrained on 2T tokens and each with a pretrained and an instruction-tuned checkpoint (Abstract; Section 1; Section 3.1).
- The only modification to Griffin is that the input embeddings are multiplied by the square root of the model width; the input and output embeddings are tied, and the factor is not applied to the output (Section 2).
- The 9B model has 8.58B total parameters, 7.53B of them outside the embeddings, a vocabulary of 256k tokens, a model width of 4,096, an RNN width of 4,096, an MLP expansion factor of 3, a depth of 38, 16 attention heads and a local attention window of 2,048 tokens (Table 1).
- Weight decay is not applied to the parameters of the recurrent (RG-LRU) layers, and the derivative through the square root in the recurrent layers is clipped to a maximum of 1,000 (Section 2).
- Pretraining uses sequences of 8,192 tokens on the same data as Gemma, primarily English web documents, mathematics and code, filtered to reduce the risk of unwanted or unsafe utterances and to filter out personal or sensitive data and all evaluation sets, with a subset of the SentencePiece tokenizer of 256k tokens (Section 3.1).
- Instruction tuning follows the Gemma approach, including an RLHF algorithm that fine-tunes the model to output responses with high reward (Section 3.2).
- RecurrentGemma has a bounded state, so it can generate sequences of arbitrary length where the KV cache of a transformer would be limited by memory (Section 4.3).

## Limits

- The report defers the exact architecture to the Griffin paper and gives no optimizer, learning-rate schedule, batch size or training precision.
- It gives no licence for the released weights; the model card [[google2024recurrentgemmacard]] gives the Gemma Terms of Use.
- It gives no maximum context length: the state is bounded and generation is not limited to a maximum sequence length.
- It does not give the parameter counts of the two sizes beyond Table 1, nor the exact number of tokens in the instruction-tuning stage.
- The benchmark and human-evaluation results are the authors' own, and the human evaluation is against a single model, Mistral 7B v0.2 Instruct.
