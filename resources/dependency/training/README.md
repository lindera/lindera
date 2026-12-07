# Training data of a dependency model

`train.lattice` is training data in the lattice format of CaboCha
(`cabocha -f1`), with the head of every bunsetsu: the six sentences of the
tests of `lindera dependency train-parser`, written for those tests, with the
feature columns of IPADIC. The tests of `lindera-binding` and of the bindings
train a chunker and a parser on it (#1544); both trainings take well under a
second on it.

It is too small to train a model to use: a model for a dictionary is trained
on a corpus, as the documentation of `lindera-dependency` describes.
