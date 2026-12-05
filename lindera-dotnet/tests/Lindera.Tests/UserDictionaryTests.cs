namespace Lindera.Tests;

/// <summary>
/// User dictionaries, and tokenizers made from a dictionary. The user
/// dictionary is that of the tests of the other bindings
/// (resources/user_dict/ipadic_simple_userdic.csv), as in
/// lindera-c/tests/c/test_forms.c.
/// </summary>
public class UserDictionaryTests
{
    private const string Text = "東京スカイツリーの最寄り駅";

    private static string UserDictionaryFile => TestSupport.RepositoryFile("resources", "user_dict", "ipadic_simple_userdic.csv");

    [Fact]
    public void A_user_dictionary_adds_its_words()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using (Tokenizer without = Tokenizer.Create(dictionary))
        {
            Assert.NotEqual("東京スカイツリー", without.Tokenize(Text)[0].Surface);
        }

        Tokenizer tokenizer;
        using (UserDictionary user = UserDictionary.LoadFor(UserDictionaryFile, dictionary))
        {
            tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = user });
        }
        // The tokenizer has a copy of the user dictionary.
        using (tokenizer)
        {
            Token first = tokenizer.Tokenize(Text)[0];
            Assert.Equal("東京スカイツリー", first.Surface);
            Assert.Equal("カスタム名詞", first.Details[0]);
        }
    }

    [Fact]
    public void A_builder_takes_the_path_of_the_user_dictionary()
    {
        using TokenizerBuilder builder = TestSupport.IpadicBuilder().SetUserDictionary(UserDictionaryFile);
        using Tokenizer tokenizer = builder.Build();
        Assert.Equal("東京スカイツリー", tokenizer.Tokenize(Text)[0].Surface);
    }

    [Fact]
    public void A_file_that_is_not_there_is_a_failure()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        var e = Assert.Throws<LinderaException>(() => UserDictionary.LoadFor("/no/such/userdic.csv", dictionary));
        Assert.NotEqual(LinderaErrorKind.Panic, e.Kind);
        Assert.NotEmpty(e.Message);
    }

    [Fact]
    public void Null_and_disposed_objects_are_refused()
    {
        Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFor(UserDictionaryFile, null!));
        Assert.Throws<ArgumentNullException>(() => Tokenizer.Create(null!));
        Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        Assert.Throws<ArgumentNullException>(() => UserDictionary.LoadFor(null!, dictionary));
        UserDictionary user = UserDictionary.LoadFor(UserDictionaryFile, dictionary);
        user.Dispose();
        user.Dispose();
        Assert.Throws<ObjectDisposedException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { UserDictionary = user }));
        dictionary.Dispose();
        Assert.Throws<ObjectDisposedException>(() => Tokenizer.Create(dictionary));
        Assert.Throws<ObjectDisposedException>(() => UserDictionary.LoadFor(UserDictionaryFile, dictionary));
    }

    [Fact]
    public void A_tokenizer_does_not_need_its_dictionary()
    {
        Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        using Tokenizer tokenizer = Tokenizer.Create(dictionary);
        dictionary.Dispose();
        Assert.Equal(["関西国際空港", "限定", "トートバッグ"], tokenizer.Tokenize("関西国際空港限定トートバッグ").Select(t => t.Surface));
    }

    [Fact]
    public void The_space_penalty_of_a_tokenizer_made_from_a_dictionary()
    {
        using Dictionary dictionary = Dictionary.Load("embedded://ipadic");
        foreach (string json in new[] { "false", """{"rules":[{"pos":["JKS"],"cost":6000}]}""" })
        {
            using Tokenizer tokenizer = Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenaltyJson = json });
            Assert.NotEmpty(tokenizer.Tokenize("東京 タワー"));
        }
        foreach (string json in new[] { "{not json", "\"auto\"" })
        {
            var e = Assert.Throws<LinderaException>(() => Tokenizer.Create(dictionary, new TokenizerOptions { SpacePenaltyJson = json }));
            Assert.Equal(LinderaErrorKind.InvalidArgument, e.Kind);
        }
    }
}
