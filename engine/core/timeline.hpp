#pragma once

#include <cstdint>
#include <stdexcept>

namespace fragtake {

// Integer source and output rates. The end tick belongs to the next clip.
class Timeline {
public:
    using Tick = std::uint32_t;
    using Frame = std::uint64_t;

    constexpr Timeline(Tick first, Tick end, Tick ticks_per_second, Tick fps)
        : first_(first), end_(end), rate_(ticks_per_second), fps_(fps) {
        if (end <= first || !rate_ || !fps_) {
            throw std::invalid_argument("Expected a nonempty interval and positive rates");
        }
    }

    constexpr Frame frame_count() const {
        const Frame scaled = Frame{end_ - first_} * fps_;
        return scaled / rate_ + (scaled % rate_ != 0);
    }

    constexpr Frame frame_at(Tick tick) const {
        if (tick < first_ || tick >= end_) {
            throw std::out_of_range("Tick outside the clip");
        }
        return Frame{tick - first_} * fps_ / rate_;
    }

private:
    Tick first_, end_, rate_, fps_;
};

} // namespace fragtake
