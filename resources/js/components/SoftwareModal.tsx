import { Button, Checkbox, Heading, Input, Link, Modal, modal, Text, Textarea } from '@fluxui-dev/react';
import { Form, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

export const operatingSystems = ['Windows', 'Mac', 'Linux', 'BSD'] as const;

export type OperatingSystem = (typeof operatingSystems)[number];

export interface Software {
    id: number;
    name: string;
    version: string | null;
    os: OperatingSystem[];
    lab: string | null;
    config: string | null;
    notes: string | null;
    is_free: boolean;
    removed_at: string | null;
}

interface SoftwareRequest {
    /** The software being changed, or nothing for a new request. */
    software?: Software;
    /** Software installed on every student PC, which belongs to no course. Only admins add it. */
    collegeWide?: boolean;
    courseCode?: string;
    lab?: string | null;
}

export function openSoftwareModal(request: SoftwareRequest) {
    modal('software').open(request);
}

export default function SoftwareModal() {
    return (
        <Modal<SoftwareRequest> name="software" flyout className="md:w-120">
            {({ payload }) => payload && <SoftwareForm request={payload} />}
        </Modal>
    );
}

function SoftwareForm({ request }: { request: SoftwareRequest }) {
    const { software, collegeWide } = request;
    const [courseCode, setCourseCode] = useState(request.courseCode ?? '');
    const { courseCodes } = usePage<{ courseCodes?: string[] }>().props;

    useEffect(() => {
        if (!collegeWide) {
            router.reload({ only: ['courseCodes'] });
        }
    }, [collegeWide]);

    const base = collegeWide ? '/college-wide' : '/software';

    const code = courseCode.trim().toUpperCase();
    const isNewCourse = code !== '' && courseCodes !== undefined && !courseCodes.includes(code);

    return (
        <div className="space-y-6">
            <div>
                <Heading size="lg">{heading(request)}</Heading>
                {collegeWide ? (
                    <Text>College-wide software is installed on every student PC on campus.</Text>
                ) : (
                    <Text>
                        Please fill in the details below. Some software is already on every student PC, so check the{' '}
                        <Link href="/college-wide">college-wide software</Link> first.
                    </Text>
                )}
            </div>

            <Form
                action={software ? `${base}/${software.id}` : base}
                method={software ? 'put' : 'post'}
                options={{ preserveScroll: true, preserveState: true }}
                onSuccess={() => modal('software').close()}
                className="space-y-6"
            >
                {({ processing }) => (
                    <>
                        <Input
                            name="name"
                            label="Name of package"
                            badge="Required"
                            placeholder="Eg, StarCCM+"
                            defaultValue={software?.name}
                            autoFocus
                        />

                        <Input
                            name="version"
                            label="Version"
                            placeholder="Eg, 2024.01.01"
                            descriptionTrailing="Leave blank if you don't know or it doesn't matter."
                            defaultValue={software?.version ?? ''}
                        />

                        <Checkbox.Group name="os" label="Operating system" defaultValue={software?.os ?? ['Windows']}>
                            {operatingSystems.map((os) => (
                                <Checkbox key={os} value={os} label={os} />
                            ))}
                        </Checkbox.Group>

                        {!collegeWide && (
                            <>
                                <Input
                                    name="course_code"
                                    label="Course code"
                                    badge="Required"
                                    placeholder="Eg, ENG1234"
                                    value={courseCode}
                                    onValueChange={setCourseCode}
                                    descriptionTrailing={
                                        isNewCourse ? 'A new course will be created for this code.' : undefined
                                    }
                                />

                                <Input
                                    name="lab"
                                    label="Lab (if known)"
                                    placeholder="Eg, Rankine 329"
                                    defaultValue={request.lab ?? ''}
                                />
                            </>
                        )}

                        <Textarea
                            name="config"
                            label="Configuration"
                            placeholder="Any additional configuration you want to add, plugins, etc."
                            defaultValue={software?.config ?? ''}
                        />

                        <Textarea
                            name="notes"
                            label="Notes"
                            placeholder="Any extra information you want to add? A website link, a note about the software, etc."
                            defaultValue={software?.notes ?? ''}
                        />

                        <Checkbox name="is_free" value="1" label="Free software?" defaultChecked={software?.is_free} />

                        <div className="flex justify-end gap-2">
                            <Modal.Close>
                                <Button type="button" variant="ghost">
                                    Cancel
                                </Button>
                            </Modal.Close>
                            <Button type="submit" variant="primary" loading={processing}>
                                {software ? 'Save changes' : collegeWide ? 'Add software' : 'Submit request'}
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </div>
    );
}

function heading({ software, collegeWide }: SoftwareRequest): string {
    if (software) {
        return `Change ${software.name}`;
    }

    return collegeWide ? 'Add college-wide software' : 'Request new software';
}
