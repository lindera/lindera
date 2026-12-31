# The dictionary of the example

`main.go` embeds this directory in the program. Before you build the example, put the files of a built dictionary here: those of the directory that an archive of a release holds (`lindera-ipadic-<version>.zip`, for example), or that `lindera dictionary build` wrote.

This file is here so that the example compiles without a dictionary. The program then says which file is missing when it runs. With a dictionary, this file is ignored.
