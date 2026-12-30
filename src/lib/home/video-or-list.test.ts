import { describe, expect, it } from "vitest";
import { canonicalPlaylistUrl, videoOrListLink } from "./video-or-list";

describe("videoOrListLink", () => {
  it("recognises an automatic mix link as a mix", () => {
    expect(
      videoOrListLink(
        "https://www.youtube.com/watch?v=abc&list=RDabc&start_radio=1"
      )
    ).toEqual({
      videoId: "abc",
      listId: "RDabc",
      isMix: true,
    });
  });

  it("recognises a video opened inside a normal playlist", () => {
    expect(videoOrListLink("https://youtu.be/abc?list=PL1")?.isMix).toBe(false);
    expect(
      videoOrListLink("https://music.youtube.com/watch?v=abc&list=OLAK1")?.videoId
    ).toBe("abc");
  });

  it("does not ask for a plain video or a plain playlist", () => {
    expect(videoOrListLink("https://www.youtube.com/watch?v=abc")).toBeNull();
    expect(videoOrListLink("https://www.youtube.com/playlist?list=PL1")).toBeNull();
    expect(videoOrListLink("https://example.com/watch?v=abc&list=PL1")).toBeNull();
    expect(videoOrListLink("not a link")).toBeNull();
  });
});

describe("canonicalPlaylistUrl", () => {
  it("rewrites non-mix watch+list URLs to the canonical playlist URL", () => {
    expect(
      canonicalPlaylistUrl("https://www.youtube.com/watch?v=abc&list=PL123")
    ).toBe("https://www.youtube.com/playlist?list=PL123");
    expect(canonicalPlaylistUrl("https://youtu.be/abc?list=PL123")).toBe(
      "https://www.youtube.com/playlist?list=PL123"
    );
    expect(
      canonicalPlaylistUrl("https://music.youtube.com/watch?v=abc&list=OLAK1")
    ).toBe("https://www.youtube.com/playlist?list=OLAK1");
  });

  it("preserves mix URLs, plain playlists, single videos, and other hosts", () => {
    const mix = "https://www.youtube.com/watch?v=abc&list=RDabc&start_radio=1";
    expect(canonicalPlaylistUrl(mix)).toBe(mix);
    const playlist = "https://www.youtube.com/playlist?list=PL123";
    expect(canonicalPlaylistUrl(playlist)).toBe(playlist);
    const single = "https://www.youtube.com/watch?v=abc";
    expect(canonicalPlaylistUrl(single)).toBe(single);
    const other = "https://example.com/watch?v=abc&list=PL123";
    expect(canonicalPlaylistUrl(other)).toBe(other);
  });
});
