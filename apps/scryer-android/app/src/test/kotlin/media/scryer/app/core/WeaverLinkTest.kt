package media.scryer.app.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class WeaverLinkTest {
    private val origin = "http://127.0.0.1:8080"
    private val weaver = "http://127.0.0.1:9090"
    private val query =
        "response_type=code&client_id=abc&redirect_uri=http%3A%2F%2F127.0.0.1%3A8080%2Fauth%2Fweaver%2Fcallback&state=s1&code_challenge=x&code_challenge_method=S256"

    @Test
    fun anAuthorizeAddressThatAnswersToThisServerIsARequest() {
        assertEquals(query, WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$query"))
    }

    @Test
    fun otherAddressesAreNotRequests() {
        for (target in listOf(
            "$weaver/oauth/authorize",
            "$weaver/oauth/authorize?",
            "$weaver/settings?$query",
            "$weaver/oauth/authorize/extra?$query",
            "weaver://127.0.0.1/oauth/authorize?$query",
            "http://user@127.0.0.1:9090/oauth/authorize?$query",
            "not a url",
        )) {
            assertNull(target, WeaverLink.authorizeQuery(origin, target))
        }
    }

    @Test
    fun aRequestThatAnswersSomewhereElseIsNotHandedOver() {
        val elsewhere = "response_type=code&redirect_uri=https%3A%2F%2Fexample.com%2Fcallback"
        assertNull(WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$elsewhere"))
        val twice = "$query&redirect_uri=https%3A%2F%2Fexample.com%2Fcallback"
        assertNull(WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$twice"))
        val none = "response_type=code&client_id=abc"
        assertNull(WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$none"))
        val broken = "redirect_uri=%zz"
        assertNull(WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$broken"))
    }

    @Test
    fun aRequestLongerThanWeaverReadsIsNotHandedOver() {
        val long = query + "&pad=" + "a".repeat(WeaverLink.MAX_QUERY_BYTES)
        assertNull(WeaverLink.authorizeQuery(origin, "$weaver/oauth/authorize?$long"))
    }

    @Test
    fun theRequestMustBeForTheServerWeaverNames() {
        assertTrue(WeaverLink.isAt(weaver, "$weaver/oauth/authorize?$query"))
        assertFalse(WeaverLink.isAt(weaver, "http://127.0.0.1:9091/oauth/authorize?$query"))
        assertFalse(WeaverLink.isAt(weaver, "http://192.168.1.5:9090/oauth/authorize?$query"))
        assertFalse(WeaverLink.isAt("not a url", "$weaver/oauth/authorize?$query"))
    }

    @Test
    fun onlyTheAskedForAddressOnThisServerIsAnAnswer() {
        assertTrue(WeaverLink.isAnswerTo(origin, query, "$origin/auth/weaver/callback?code=c&state=s1"))
        assertTrue(WeaverLink.isAnswerTo(origin, query, "$origin/auth/weaver/callback?error=access_denied&state=s1"))
        for (answer in listOf(
            "$origin/settings/security?code=c",
            "http://127.0.0.1:9090/auth/weaver/callback?code=c",
            "https://example.com/auth/weaver/callback?code=c",
            "http://user@127.0.0.1:8080/auth/weaver/callback?code=c",
            "$origin/auth/weaver/callback?code=c#pair=x",
            "javascript:alert(1)",
            "",
        )) {
            assertFalse(answer, WeaverLink.isAnswerTo(origin, query, answer))
        }
    }

    @Test
    fun resultCodesReadAsAnswers() {
        assertEquals(WeaverLink.Answer.OK, WeaverLink.Answer.of(-1))
        assertEquals(WeaverLink.Answer.BACKED_OUT, WeaverLink.Answer.of(0))
        assertEquals(WeaverLink.Answer.NOT_RECOGNISED, WeaverLink.Answer.of(1))
        assertEquals(WeaverLink.Answer.NOT_STARTED, WeaverLink.Answer.of(2))
        assertEquals(WeaverLink.Answer.BACKED_OUT, WeaverLink.Answer.of(7))
    }

    @Test
    fun thePageAskingWhereWeaverRunsIsRecognisedByItsPath() {
        assertTrue(WeaverLink.isAddressRequest("http://127.0.0.1:8080/device/weaver-address"))
        assertFalse(WeaverLink.isAddressRequest("http://127.0.0.1:8080/device/weaver-address/more"))
        assertFalse(WeaverLink.isAddressRequest("http://127.0.0.1:8080/setup"))
    }

    @Test
    fun theAnswerCarriesWeaversOriginOrTheReason() {
        val origin = "http://127.0.0.1:8080"
        assertEquals(
            "http://127.0.0.1:8080/setup?tv=downloader&weaver_origin=http%3A%2F%2F127.87.86.1%3A9090",
            WeaverLink.addressAnswer(origin, "http://127.87.86.1:9090", null),
        )
        assertEquals(
            "http://127.0.0.1:8080/setup?tv=downloader&weaver_problem=NOT_INSTALLED",
            WeaverLink.addressAnswer(origin, null, WeaverLink.AddressProblem.NOT_INSTALLED),
        )
        // A reason wins over an address, and an address that is no plain origin is no answer.
        for (bad in listOf("javascript:alert(1)", "http://user@host:1", "http://host/path", "http://host?x=1", "nonsense")) {
            assertEquals(
                "http://127.0.0.1:8080/setup?tv=downloader&weaver_problem=NO_ADDRESS",
                WeaverLink.addressAnswer(origin, bad, null),
            )
        }
        assertEquals(
            "http://127.0.0.1:8080/setup?tv=downloader&weaver_problem=NOT_STARTED",
            WeaverLink.addressAnswer(origin, "http://127.87.86.1:9090", WeaverLink.AddressProblem.NOT_STARTED),
        )
    }

    @Test
    fun anAnswerThatIsNotYesHasAReason() {
        assertEquals(null, WeaverLink.addressProblem(WeaverLink.Answer.OK))
        assertEquals(WeaverLink.AddressProblem.NOT_STARTED, WeaverLink.addressProblem(WeaverLink.Answer.NOT_STARTED))
        assertEquals(WeaverLink.AddressProblem.NOT_RECOGNISED, WeaverLink.addressProblem(WeaverLink.Answer.NOT_RECOGNISED))
        assertEquals(WeaverLink.AddressProblem.NO_ADDRESS, WeaverLink.addressProblem(WeaverLink.Answer.BACKED_OUT))
    }
}
