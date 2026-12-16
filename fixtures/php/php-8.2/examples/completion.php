<?php

namespace Arp\Fixture\Examples;

use Arp\Fixture\Greeting;

final class CompletionProbe
{
    public function classType(Greet $subject)
    {
    }

    public function methodCall(Greeting $subject)
    {
        $subject->mess();
    }
}
