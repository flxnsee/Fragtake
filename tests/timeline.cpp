#include "timeline.hpp"
#include <array>

using fragtake::Timeline;

constexpr Timeline d6{640, 1024, 64, 60};
static_assert(d6.frame_count() == 360);
static_assert(d6.frame_at(640) == 0);
static_assert(d6.frame_at(896) == 240);
static_assert(d6.frame_at(1023) == 359);
static_assert(Timeline{0, 65, 64, 60}.frame_count() == 61);
static_assert(Timeline{0, 1, 64, 240}.frame_count() == 4);
static_assert(Timeline{0, 0xffffffffu, 1, 240}.frame_count() == 1030792150800ULL);

int main() {
    for (auto tick : {639u, 1024u}) {
        try {
            d6.frame_at(tick);
            return 1;
        } catch (const std::out_of_range&) {}
    }
    for (auto args : {std::array<unsigned, 4>{1, 1, 64, 60},
                      {2, 1, 64, 60}, {0, 1, 0, 60}, {0, 1, 64, 0}}) {
        const auto& a = args;
        try {
            Timeline invalid{a[0], a[1], a[2], a[3]};
            return 2;
        } catch (const std::invalid_argument&) {}
    }
    return 0;
}
